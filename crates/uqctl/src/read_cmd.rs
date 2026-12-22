//! `uqctl read`: copy the words, or what a QR code says, from the screen or a picture. Everything
//! is done on this computer: `tesseract` reads the text (its `tesseract-data-*` packages are the
//! languages) and the codes are read here. The picture is never saved.
//!
//! `pick` opens the shell's area picker, which then runs `area` or `screen`. What was found goes on
//! the clipboard and in the shell's card (`shell/screenshot/FoundCard.qml`); `--json` prints it
//! instead, for apps.

mod codes;
mod color;
mod picture;
mod text;

use clap::Subcommand;
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

#[derive(Subcommand)]
pub(crate) enum ReadCmd {
    /// Pick an area, a window or the screen, and copy what it says.
    Pick,
    /// Pick a colour with a magnifier, and copy it as "#rrggbb". Esc picks none.
    Color,
    /// That area of the screen ("X,Y WxH").
    Area {
        geometry: String,
        #[arg(long)]
        json: bool,
    },
    /// A whole screen: the named output, or all of them.
    Screen {
        output: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// A PNG file, or `-` for one on standard input.
    File {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

/// What was read, as the shell's card and `--json` get it.
#[derive(Debug, Default, Serialize, PartialEq)]
pub(crate) struct Found {
    /// The text, "" for none.
    pub text: String,
    pub codes: Vec<codes::Code>,
    /// Why there is no text when it couldn't be looked for: "tesseract" (not installed),
    /// "languages" (no language data), or "failed". "" otherwise.
    pub missing: &'static str,
    /// The colour picked, "#rrggbb", or "".
    pub color: String,
    /// What went on the clipboard: "text", "code", "color" or "".
    pub copied: &'static str,
}

const SHELL: &str = "/usr/share/uq/shell";

fn shell_dir() -> String {
    std::env::var("UQ_SHELL_DIR").unwrap_or_else(|_| SHELL.into())
}

/// Ask the shell over `qs ipc`; whether it answered "ok".
fn shell_call(args: &[&str]) -> bool {
    Command::new("qs")
        .args(["ipc", "-p", &shell_dir(), "call"])
        .args(args)
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim_end()
                .ends_with("ok")
        })
}

fn notify(summary: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "uQ", "-i", "edit-copy", "--", summary, body])
        .status();
}

/// "X,Y WxH", as `grim -g` and the picker spell it.
fn valid_geometry(s: &str) -> bool {
    let num = |t: &str| t.strip_prefix('-').unwrap_or(t).parse::<u32>().is_ok();
    let size = |t: &str| t.parse::<u32>().is_ok_and(|n| n > 0);
    s.split_once(' ').is_some_and(|(at, wh)| {
        at.split_once(',').is_some_and(|(x, y)| num(x) && num(y))
            && wh.split_once('x').is_some_and(|(w, h)| size(w) && size(h))
    })
}

fn valid_output(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// A capture as PNG bytes, straight from grim.
fn grab(args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("grim")
        .args(["-l", "1"])
        .args(args)
        .arg("-")
        .output()
        .map_err(|e| format!("grim: {e}"))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err("the screen couldn't be captured".into());
    }
    Ok(out.stdout)
}

/// Read a PNG: its codes and its text. A code's own squares are not text, so when the picture has a
/// code the text is only kept when there are real words beside it.
pub(crate) fn read_png(png: &[u8]) -> Result<Found, String> {
    let pic = picture::Grey::from_png(png)?;
    let codes = codes::find(&pic);
    let mut found = Found::default();
    match text::read(&pic) {
        Ok(t) if codes.is_empty() || text::has_words(&t) => found.text = t,
        Ok(_) => {}
        Err(why) => found.missing = why,
    }
    found.codes = codes;
    Ok(found)
}

fn copy(text: &str) -> bool {
    let child = Command::new("wl-copy")
        .args(["--type", "text/plain;charset=utf-8"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    let wrote = child
        .stdin
        .take()
        .is_some_and(|mut i| i.write_all(text.as_bytes()).is_ok());
    child.wait().is_ok_and(|s| s.success()) && wrote
}

/// How much text the card is handed; the clipboard always gets all of it.
const CARD_TEXT: usize = 4000;

fn show(mut found: Found) -> ExitCode {
    // One thing goes on the clipboard: the code when there is one, for it was aimed at.
    if !found.color.is_empty() {
        if copy(&found.color) {
            found.copied = "color";
        }
    } else if let Some(c) = found.codes.first() {
        if copy(&c.data) {
            found.copied = "code";
        }
    } else if !found.text.is_empty() && copy(&found.text) {
        found.copied = "text";
    }
    if found.text.chars().count() > CARD_TEXT {
        found.text = found.text.chars().take(CARD_TEXT).collect::<String>() + "…";
    }
    let json = serde_json::to_string(&found).expect("plain data");
    if !shell_call(&["readscreen", "found", &json]) {
        let body = match found.codes.first() {
            _ if !found.color.is_empty() => found.color.as_str(),
            Some(c) => c.data.as_str(),
            None => found.text.as_str(),
        };
        match (body, found.missing) {
            ("", "tesseract") => notify(
                "Text can't be read yet",
                "Install tesseract and tesseract-data-eng (or your language's data).",
            ),
            ("", _) => notify("Nothing to copy", "No text or QR code was found there."),
            (b, _) => notify("Copied to the clipboard", b),
        }
    }
    ExitCode::SUCCESS
}

fn finish(png: Result<Vec<u8>, String>, json: bool) -> ExitCode {
    if !json {
        shell_call(&["readscreen", "reading"]);
    }
    match png.and_then(|p| read_png(&p)) {
        Ok(f) if json => {
            println!("{}", serde_json::to_string(&f).expect("plain data"));
            ExitCode::SUCCESS
        }
        Ok(f) => show(f),
        Err(e) => {
            eprintln!("uqctl read: {e}");
            if !json {
                shell_call(&["readscreen", "dismiss"]);
                notify("Couldn't read the screen", &e);
            }
            ExitCode::FAILURE
        }
    }
}

pub(crate) fn run(cmd: ReadCmd) -> ExitCode {
    match cmd {
        ReadCmd::Pick => {
            if shell_call(&["areapick", "open", "read"]) {
                return ExitCode::SUCCESS;
            }
            eprintln!("uqctl read: the area picker needs the uQ shell");
            ExitCode::FAILURE
        }
        ReadCmd::Color => match color::pick() {
            Ok(Some(color)) => show(Found {
                color,
                ..Found::default()
            }),
            Ok(None) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("uqctl read: {e}");
                notify("Colours can't be picked yet", &e);
                ExitCode::FAILURE
            }
        },
        ReadCmd::Area { geometry, json } if valid_geometry(&geometry) => {
            finish(grab(&["-g", &geometry]), json)
        }
        ReadCmd::Screen { output: None, json } => finish(grab(&[]), json),
        ReadCmd::Screen {
            output: Some(o),
            json,
        } if valid_output(&o) => finish(grab(&["-o", &o]), json),
        ReadCmd::Area { .. } | ReadCmd::Screen { .. } => {
            eprintln!("uqctl read: the area is \"X,Y WxH\", the screen a name such as DP-1");
            ExitCode::from(2)
        }
        ReadCmd::File { path, json } => {
            let png = if path.as_os_str() == "-" {
                picture::read_limited(std::io::stdin())
            } else {
                std::fs::File::open(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))
                    .and_then(picture::read_limited)
            };
            finish(png, json)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_and_outputs_are_checked() {
        for ok in ["0,0 1x1", "-1920,40 640x480"] {
            assert!(valid_geometry(ok), "{ok}");
        }
        for bad in ["", "1,2", "1,2 0x5", "a,b 1x1", "1,2 3x4 5", "--1,2 3x4"] {
            assert!(!valid_geometry(bad), "{bad}");
        }
        assert!(valid_output("HDMI-A-1"));
        assert!(!valid_output("-o") && !valid_output("") && !valid_output("a b"));
    }
}
