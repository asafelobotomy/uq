//! Maths typed the way people say or write it, rewritten to the symbols the tokenizer reads:
//! `what is 2 plus 2`, `5 squared`, `10 percent of 50`, `square root of 81`, `1920x1080`, `√9`,
//! `2²`, and a trailing `=` or `?`. Anything it doesn't know is left as typed, so the tokenizer
//! still refuses words it can't read (`7-zip`, `c++`).

/// Leading phrases that only ask for the answer.
const ASKS: [&str; 7] = [
    "what is ",
    "what's ",
    "whats ",
    "calculate ",
    "calc ",
    "compute ",
    "how much is ",
];

/// Whole-word phrases and their symbols (matched with a space or the end on each side).
const WORDS: [(&str, &str); 13] = [
    ("multiplied by", "*"),
    ("divided by", "/"),
    ("to the power of", "^"),
    ("square root of", "sqrt"),
    ("cube root of", "cbrt"),
    ("per cent", "%"),
    ("percent", "%"),
    ("squared", "^2"),
    ("cubed", "^3"),
    ("plus", "+"),
    ("minus", "-"),
    ("times", "*"),
    ("modulo", "mod"),
];

const SUPERSCRIPTS: [(char, char); 10] = [
    ('⁰', '0'),
    ('¹', '1'),
    ('²', '2'),
    ('³', '3'),
    ('⁴', '4'),
    ('⁵', '5'),
    ('⁶', '6'),
    ('⁷', '7'),
    ('⁸', '8'),
    ('⁹', '9'),
];

/// The query (already lower-cased, without a leading `=`) in the tokenizer's symbols.
pub(crate) fn normalise(q: &str) -> String {
    let mut s = q.trim().to_string();
    for ask in ASKS {
        if let Some(rest) = s.strip_prefix(ask) {
            s = rest.trim_start().to_string();
            break;
        }
    }
    while let Some(rest) = s.strip_suffix(['=', '?']) {
        s = rest.trim_end().to_string();
    }
    let mut padded = format!(" {s} ");
    for (word, sym) in WORDS {
        // `5 squared` → `5^2` and `10 percent` → `10%`: these hold on to the number before.
        let lead = if sym.starts_with(['^', '%']) { "" } else { " " };
        padded = padded.replace(&format!(" {word} "), &format!("{lead}{sym} "));
    }
    let s = padded.replace('√', " sqrt ");
    superscripts(&times_x(s.trim()))
}

/// `2x3`, `2 x 3`, `(1+1)x2`: an `x` between two values multiplies. `0x1f` stays hexadecimal.
fn times_x(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &ch) in c.iter().enumerate() {
        if ch == 'x' && is_times(&c, i) {
            out.push('*');
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_times(c: &[char], i: usize) -> bool {
    let before = c[..i].iter().rev().find(|ch| !ch.is_whitespace());
    let after = c[i + 1..].iter().find(|ch| !ch.is_whitespace());
    let value_end = before.is_some_and(|ch| ch.is_ascii_digit() || *ch == ')' || *ch == '.');
    let value_start = after.is_some_and(|ch| ch.is_ascii_digit() || *ch == '(' || *ch == '.');
    if !value_end || !value_start {
        return false;
    }
    // `0x…` right against a lone 0 is a hexadecimal number.
    let hex =
        i >= 1 && c[i - 1] == '0' && (i < 2 || !(c[i - 2].is_ascii_digit() || c[i - 2] == '.'));
    !hex
}

/// `2²` → `2^2`, `10⁻³` stays unread (no superscript minus).
fn superscripts(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_power = false;
    for ch in s.chars() {
        match SUPERSCRIPTS.iter().find(|(sup, _)| *sup == ch) {
            Some((_, digit)) => {
                if !in_power {
                    out.push('^');
                    in_power = true;
                }
                out.push(*digit);
            }
            None => {
                in_power = false;
                out.push(ch);
            }
        }
    }
    out
}
