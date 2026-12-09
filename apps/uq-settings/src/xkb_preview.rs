//! The keys of a keyboard layout, for the Input page's preview: what each key of the main block
//! types plain and with Shift, compiled by xkbcommon exactly as for a real keyboard. Nothing is
//! changed; a layout or variant name that isn't a plain code is refused before xkbcommon sees it.

use serde_json::{Value, json};
use xkbcommon::xkb;

/// The main block, row by row, as evdev keycodes: the number row, then QWERTY, ASDF and ZXCV
/// (86 is the extra key left of Z on ISO keyboards).
const ROWS: [&[u32]; 4] = [
    &[41, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
    &[16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 43],
    &[30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40],
    &[86, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53],
];

/// Dead keys type nothing by themselves; they show the accent they add.
const DEAD: [(&str, &str); 10] = [
    ("dead_acute", "´"),
    ("dead_grave", "`"),
    ("dead_circumflex", "^"),
    ("dead_tilde", "~"),
    ("dead_diaeresis", "¨"),
    ("dead_cedilla", "¸"),
    ("dead_caron", "ˇ"),
    ("dead_abovering", "°"),
    ("dead_macron", "¯"),
    ("dead_breve", "˘"),
];

/// An xkb layout or variant code: lowercase letters, digits and `_-()`, at most 40.
fn plain_code(s: &str) -> bool {
    s.len() <= 40
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-()".contains(&b))
}

/// What one keysym shows on a key cap: its character, a dead key's accent, or "".
fn cap(sym: xkb::Keysym) -> String {
    let text = xkb::keysym_to_utf8(sym);
    let text = text.trim_end_matches('\0');
    if !text.is_empty() && !text.chars().any(char::is_control) {
        return text.to_string();
    }
    let name = xkb::keysym_get_name(sym);
    DEAD.iter()
        .find(|(n, _)| *n == name)
        .map(|(_, s)| (*s).to_string())
        .unwrap_or_default()
}

/// `{"rows": [[{"base", "shift"}]]}` for `layout` (with `variant`, "" for the standard one), or
/// `{"error": …}` in plain words.
pub fn keys(layout: &str, variant: &str) -> Value {
    if layout.is_empty() || !plain_code(layout) || !plain_code(variant) {
        return json!({"error": "That isn't a layout code."});
    }
    let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let Some(km) = xkb::Keymap::new_from_names(
        &ctx,
        "",
        "",
        layout,
        variant,
        None,
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    ) else {
        return json!({"error": "This layout can't be shown: the system's layout files don't have it."});
    };
    let level = |code: u32, n: u32| {
        km.key_get_syms_by_level((code + 8).into(), 0, n)
            .first()
            .map(|s| cap(*s))
            .unwrap_or_default()
    };
    let rows: Vec<Value> = ROWS
        .iter()
        .map(|row| {
            row.iter()
                .map(|&code| json!({"base": level(code, 0), "shift": level(code, 1)}))
                .collect()
        })
        .collect();
    json!({ "rows": rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(v: &Value, r: usize) -> Vec<String> {
        v["rows"][r]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k["base"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn layouts_show_their_own_keys() {
        let us = keys("us", "");
        if us.get("error").is_some() {
            eprintln!("no xkeyboard-config here: {us}");
            return;
        }
        assert_eq!(row(&us, 1)[..3], ["q", "w", "e"]);
        assert_eq!(us["rows"][0][1]["shift"], "!");
        let de = keys("de", "");
        assert_eq!(row(&de, 1)[5], "z", "German swaps Y and Z");
        assert_eq!(row(&de, 0)[12], "´", "a dead key shows its accent");
        let fr = keys("fr", "");
        assert_eq!(row(&fr, 1)[..2], ["a", "z"]);
        let dvorak = keys("us", "dvorak");
        assert_eq!(row(&dvorak, 2)[..3], ["a", "o", "e"]);
    }

    #[test]
    fn odd_codes_are_refused() {
        for (l, v) in [
            ("", ""),
            ("US", ""),
            ("us;rm", ""),
            ("us", "a b"),
            ("us", "../x"),
        ] {
            assert!(keys(l, v).get("error").is_some(), "{l:?} {v:?}");
        }
        assert!(keys("no-such-layout", "").get("error").is_some());
    }
}
