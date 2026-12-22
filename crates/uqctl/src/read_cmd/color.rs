//! The colour of one spot on the screen, picked with hyprpicker's magnifier.

use std::process::{Command, Stdio};

/// "#rrggbb" for a click, `Ok(None)` for Esc.
pub(super) fn pick() -> Result<Option<String>, String> {
    let out = Command::new("hyprpicker")
        .args(["--format=hex", "--quiet"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|_| "Install hyprpicker to pick colours from the screen.".to_string())?;
    Ok(parse(&String::from_utf8_lossy(&out.stdout)))
}

/// The last colour printed.
fn parse(out: &str) -> Option<String> {
    let t = out.split_whitespace().last()?.to_ascii_lowercase();
    let hex = t.strip_prefix('#')?;
    (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_or_nothing() {
        assert_eq!(parse("#8AB4F8\n").as_deref(), Some("#8ab4f8"));
        for bad in ["", "#12", "8ab4f8", "#8ab4fg", "cancelled"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
