//! Calculator provider for the look=see>do_ `=` queries (uQ's calculator: there is no KCalc).
//!
//! Tokenizer plus precedence climbing with explicit stacks (no recursion), so
//! hostile input cannot overflow the stack. Nothing here executes code.
//!
//! Accepts `+ - * / ^ mod`, `×` `÷` `−` `·` and `**`, implicit multiplication (`2pi`, `3(1+1)`),
//! percentages (`18% of 2450`, `2450 + 18%`), factorials (`5!`), degrees (`sin(30°)`),
//! `1e3`, `1,234,567`, `0xff`/`0b101`/`0o17`, a trailing `in hex|bin|oct|dec`, `ans` (the last
//! result copied) and the functions in [`FUNCTIONS`], with or without brackets (`sqrt 16`).
//! words.rs reads maths typed in words (`what is 5 squared`, `2x3`, `√9`, `2²`).
//!
//! A sum still being typed counts: `(2+3` is closed for you and `12 *` shows 12 until the next
//! number comes, so look=see>do_'s calculator stays put while you type. Such a row is `pending`.

use std::sync::Mutex;

use serde::Serialize;
mod eval;
mod words;
use eval::*;

const MAX_LEN: usize = 256;
const MAX_DEPTH: usize = 32;
const FUNCTIONS: [&str; 19] = [
    "sqrt", "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "ln",
    "log", "log2", "exp", "abs", "round", "floor", "ceil",
];
/// Functions that work without brackets (`sqrt 16`); the rest are everyday words.
const BARE_FUNCTIONS: [&str; 15] = [
    "sqrt", "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "ln",
    "log", "log2", "exp",
];
/// Integers up to here are exact in an f64, so they print in full.
const EXACT: f64 = 9_007_199_254_740_992.0;

/// The last result copied from the calculator row: what `ans` means.
static ANS: Mutex<Option<f64>> = Mutex::new(None);

/// One search result row, shared by all built-in providers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ProviderItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub icon: String,
    pub score: f64,
    pub actions: Vec<String>,
    /// Calculator only: the sum is still being typed (a trailing operator was left out).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pending: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Base {
    Dec,
    Hex,
    Bin,
    Oct,
}

/// True when the query is maths rather than a search: a leading `=`, or numbers joined by an
/// operator, a function, a percentage, a factorial or degrees (`2+2`, `sqrt 9`, `5!`, `18% of
/// 50`, `2x3`, `12 *` while typing), a radix number or a base conversion. A bare number, a
/// leading minus (`-5`) and words the calculator doesn't know (`7-zip`, `c++`) are searches.
pub(crate) fn applies(query: &str) -> bool {
    if query.starts_with('=') {
        return true;
    }
    let q = words::normalise(&query.trim().to_lowercase());
    let (expr, base) = split_base(&q);
    let radix = ["0x", "0b", "0o"]
        .iter()
        .any(|p| q.len() > 2 && q.starts_with(p));
    let Some(tokens) = tokenize(expr) else {
        return false;
    };
    if base != Base::Dec || radix {
        return true;
    }
    let mut seen_value = false;
    let mut operator = false;
    for t in &tokens {
        match t {
            Tok::Num(_) | Tok::Const(_) => seen_value = true,
            Tok::Func(_) | Tok::Percent | Tok::Fact | Tok::Deg | Tok::Of => operator = true,
            Tok::Bin(_) if seen_value => operator = true,
            _ => {}
        }
    }
    seen_value && operator
}

/// Evaluate the query (a leading `=` is stripped) and format the result.
#[cfg(test)]
pub(crate) fn evaluate(query: &str) -> Option<String> {
    let ans = *ANS.lock().unwrap_or_else(|e| e.into_inner());
    evaluate_with(query, ans)
}

/// Evaluate and keep the value as `ans` for the next query (the row was copied).
pub(crate) fn remember(query: &str) -> Option<String> {
    let mut ans = ANS.lock().unwrap_or_else(|e| e.into_inner());
    let (v, base, _) = compute(query, *ans)?;
    let shown = format_in(v, base)?;
    *ans = Some(v);
    Some(shown)
}

#[cfg(test)]
fn evaluate_with(query: &str, ans: Option<f64>) -> Option<String> {
    let (v, base, _) = compute(query, ans)?;
    format_in(v, base)
}

/// The value, the base to show it in, and whether the sum is still being typed.
fn compute(query: &str, ans: Option<f64>) -> Option<(f64, Base, bool)> {
    if query.chars().count() > MAX_LEN {
        return None;
    }
    let expr = query
        .strip_prefix('=')
        .unwrap_or(query)
        .trim()
        .to_lowercase();
    let expr = words::normalise(&expr);
    let (expr, base) = split_base(&expr);
    let mut tokens = tokenize(expr)?;
    let pending = complete(&mut tokens)?;
    Some((eval(&tokens, ans)?, base, pending))
}

/// A sum being typed: drop a trailing operator, function or `(` (true: something was left
/// out) and close any brackets still open. None when there are more `)` than `(`.
fn complete(tokens: &mut Vec<Tok>) -> Option<bool> {
    let mut pending = false;
    while matches!(
        tokens.last(),
        Some(Tok::Bin(_) | Tok::Func(_) | Tok::LParen | Tok::Of)
    ) {
        tokens.pop();
        pending = true;
    }
    let mut depth = 0i64;
    for t in tokens.iter() {
        match t {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    tokens.extend(std::iter::repeat_n(Tok::RParen, depth as usize));
    Some(pending)
}

/// The calculator row. A lone `=` opens the calculator at 0, pending, before anything is typed.
pub(crate) fn item(query: &str) -> Option<ProviderItem> {
    let expr = query.strip_prefix('=').unwrap_or(query).trim();
    let (title, pending) = if expr.is_empty() && query.starts_with('=') {
        ("0".to_string(), true)
    } else {
        let ans = *ANS.lock().unwrap_or_else(|e| e.into_inner());
        let (v, base, pending) = compute(query, ans)?;
        (format_in(v, base)?, pending)
    };
    Some(ProviderItem {
        id: "calc".into(),
        title,
        subtitle: shown_sum(expr),
        icon: "accessories-calculator".into(),
        score: 1.0,
        actions: vec!["copy".into()],
        pending,
    })
}

/// The sum the answer is for, as the calculator reads it: words turned into symbols and the
/// brackets still open closed (`what is 2 times (3+4` → `2 * (3+4)`).
fn shown_sum(expr: &str) -> String {
    let s = words::normalise(&expr.to_lowercase());
    let open = s
        .matches('(')
        .count()
        .saturating_sub(s.matches(')').count());
    let (sum, base) = split_base(&s);
    let tail = &s[sum.len()..];
    let closed = format!("{}{}", sum.trim_end(), ")".repeat(open));
    if base == Base::Dec && tail.trim().is_empty() {
        closed
    } else {
        format!("{closed}{tail}")
    }
}

/// `255 in hex` → (`255`, Hex). Also `to`/`as`, and the long names.
fn split_base(q: &str) -> (&str, Base) {
    let q = q.trim_end();
    let Some((head, last)) = q.rsplit_once(char::is_whitespace) else {
        return (q, Base::Dec);
    };
    let base = match last {
        "hex" | "hexadecimal" => Base::Hex,
        "bin" | "binary" => Base::Bin,
        "oct" | "octal" => Base::Oct,
        "dec" | "decimal" => Base::Dec,
        _ => return (q, Base::Dec),
    };
    match head.trim_end().rsplit_once(char::is_whitespace) {
        Some((expr, "in" | "to" | "as")) if !expr.trim().is_empty() => (expr, base),
        _ => (q, Base::Dec),
    }
}

fn val(v: f64) -> Val {
    Val { v, pct: false }
}

fn format_in(v: f64, base: Base) -> Option<String> {
    if base == Base::Dec {
        return format_number(v);
    }
    if !v.is_finite() || v.fract() != 0.0 || v.abs() > EXACT {
        return None;
    }
    let (sign, n) = (if v < 0.0 { "-" } else { "" }, v.abs() as u64);
    Some(match base {
        Base::Hex => format!("{sign}0x{n:x}"),
        Base::Bin => format!("{sign}0b{n:b}"),
        _ => format!("{sign}0o{n:o}"),
    })
}

fn format_number(v: f64) -> Option<String> {
    if !v.is_finite() {
        return None;
    }
    // Whole numbers that an f64 holds exactly print in full (2^53, 20!).
    if v.fract() == 0.0 && v.abs() <= EXACT {
        return Some(format!("{}", v as i64));
    }
    // Round to 12 significant digits via scientific formatting.
    let rounded: f64 = format!("{v:.11e}").parse().ok()?;
    if rounded == 0.0 {
        return Some("0".into());
    }
    let mag = rounded.abs();
    Some(if !(1e-6..1e15).contains(&mag) {
        format!("{rounded:e}")
    } else {
        format!("{rounded}")
    })
}

#[cfg(test)]
#[path = "calc_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "calc/words_tests.rs"]
mod words_tests;
