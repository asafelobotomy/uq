//! The GVariant text `gsettings` prints (`list-recursively`, `monitor`), for the types desktop
//! settings use: booleans, numbers, strings and string lists. Anything else is `None`, and that
//! key is left out.

use zbus::{OwnedVariant, Variant};

/// One value: `'Inter 11'`, `uint32 24`, `true`, `1.0`, `['a', 'b']`, `@as []`.
pub fn parse(value: &str) -> Option<OwnedVariant> {
    let t = value.trim();
    if let Some(rest) = t.strip_prefix("@as ") {
        return strings(rest.trim()).and_then(list);
    }
    if t.starts_with('[') {
        return strings(t).and_then(list);
    }
    if t.starts_with('\'') || t.starts_with('"') {
        let (s, rest) = string(t)?;
        return rest.trim().is_empty().then(|| text(s));
    }
    match t {
        "true" => return Some(OwnedVariant::from(true)),
        "false" => return Some(OwnedVariant::from(false)),
        _ => {}
    }
    if let Some((kind, n)) = t.split_once(' ') {
        return match kind {
            "uint32" => n.parse::<u32>().ok().map(OwnedVariant::from),
            "int32" => n.parse::<i32>().ok().map(OwnedVariant::from),
            "uint64" => n.parse::<u64>().ok().map(OwnedVariant::from),
            "int64" => n.parse::<i64>().ok().map(OwnedVariant::from),
            "double" => n.parse::<f64>().ok().map(OwnedVariant::from),
            _ => None,
        };
    }
    // Untyped numbers are int32, or double with a point or an exponent.
    if t.contains(['.', 'e', 'E']) && !t.contains("inf") && !t.contains("nan") {
        return t.parse::<f64>().ok().map(OwnedVariant::from);
    }
    t.parse::<i32>().ok().map(OwnedVariant::from)
}

/// A string value (`s`).
pub fn text(s: impl Into<String>) -> OwnedVariant {
    OwnedVariant::from(zbus::Str::from(s.into()))
}

fn list(v: Vec<String>) -> Option<OwnedVariant> {
    Variant::from(v).try_into_owned().ok()
}

/// `['a', "b's"]` or `[]`.
fn strings(t: &str) -> Option<Vec<String>> {
    let mut rest = t.strip_prefix('[')?.trim_start();
    let mut out = Vec::new();
    loop {
        if let Some(after) = rest.strip_prefix(']') {
            return after.trim().is_empty().then_some(out);
        }
        let (s, after) = string(rest)?;
        out.push(s);
        rest = after.trim_start();
        if let Some(after) = rest.strip_prefix(',') {
            rest = after.trim_start();
        } else if !rest.starts_with(']') {
            return None;
        }
    }
}

/// A quoted string at the start of `t` (single or double quotes, GVariant escapes) and the rest.
fn string(t: &str) -> Option<(String, &str)> {
    let quote = t.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let mut out = String::new();
    let mut chars = t[1..].char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            c if c == quote => return Some((out, &t[1 + i + 1..])),
            '\\' => {
                let (_, e) = chars.next()?;
                match e {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'u' => {
                        let hex: String = (0..4)
                            .filter_map(|_| chars.next().map(|(_, c)| c))
                            .collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    other => out.push(other),
                }
            }
            c => out.push(c),
        }
    }
    None
}

/// A `gsettings monitor` line: `key: value`.
pub fn monitor_line(line: &str) -> Option<(&str, OwnedVariant)> {
    let (key, value) = line.split_once(": ")?;
    Some((key.trim(), parse(value)?))
}

/// A `gsettings list-recursively` line: `schema key value`.
pub fn listed_line(line: &str) -> Option<(&str, &str, OwnedVariant)> {
    let (schema, rest) = line.trim().split_once(' ')?;
    let (key, value) = rest.split_once(' ')?;
    Some((schema, key, parse(value)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> OwnedVariant {
        text(v)
    }

    #[test]
    fn scalars() {
        assert_eq!(parse("'Inter 11'"), Some(s("Inter 11")));
        assert_eq!(parse("\"it's\""), Some(s("it's")));
        assert_eq!(parse(r"'a\'b\\c\u00e9'"), Some(s("a'b\\cé")));
        assert_eq!(parse("true"), Some(OwnedVariant::from(true)));
        assert_eq!(parse("false"), Some(OwnedVariant::from(false)));
        assert_eq!(parse("uint32 24"), Some(OwnedVariant::from(24u32)));
        assert_eq!(parse("-1"), Some(OwnedVariant::from(-1i32)));
        assert_eq!(parse("1.0"), Some(OwnedVariant::from(1.0f64)));
        assert_eq!(parse("int64 7"), Some(OwnedVariant::from(7i64)));
    }

    #[test]
    fn string_lists() {
        let v = parse("['a', \"b's\"]").unwrap();
        assert_eq!(v.value_signature().to_string(), "as");
        assert_eq!(
            Vec::<String>::try_from(v).unwrap(),
            ["a".to_string(), "b's".to_string()]
        );
        let empty = parse("@as []").unwrap();
        assert_eq!(empty.value_signature().to_string(), "as");
        assert!(Vec::<String>::try_from(empty).unwrap().is_empty());
    }

    #[test]
    fn what_isnt_understood_is_none() {
        for t in [
            "",
            "'open",
            "'a' trailing",
            "(1, 2)",
            "@a{sv} {}",
            "byte 0x01",
            "['a' 'b']",
            "[1, 2]",
            "nan",
        ] {
            assert_eq!(parse(t), None, "{t}");
        }
    }

    #[test]
    fn lines() {
        let (k, v) = monitor_line("color-scheme: 'prefer-dark'").unwrap();
        assert_eq!((k, v), ("color-scheme", s("prefer-dark")));
        let (schema, k, v) =
            listed_line("org.gnome.desktop.privacy old-files-age uint32 30").unwrap();
        assert_eq!(
            (schema, k, v),
            (
                "org.gnome.desktop.privacy",
                "old-files-age",
                OwnedVariant::from(30u32)
            )
        );
        let (_, k, v) =
            listed_line("org.gnome.desktop.wm.preferences titlebar-font 'Adwaita Sans Bold 11'")
                .unwrap();
        assert_eq!((k, v), ("titlebar-font", s("Adwaita Sans Bold 11")));
        assert!(monitor_line("no separator").is_none());
    }
}
