//! Dolphin set up for uQ. uqd does this when it applies a theme (only in a uQ session), and each
//! step only adds what is missing, so a choice made in Dolphin is kept:
//!
//! - its right-click menu loses Plasma's own submenus (`crate::servicemenus`);
//! - its Terminal panel (F4) is hidden while Konsole isn't installed. The panel embeds Konsole
//!   and otherwise only says "Konsole is not installed"; "Open Terminal" (Shift+F4) still opens
//!   uQ's terminal. This is KDE's own switch, `[KDE Action Restrictions]
//!   action/show_terminal_panel=false` in `~/.config/kdeglobals`, and uqd takes it out again once
//!   Konsole is installed. It is skipped while app theming is switched off, which leaves
//!   `kdeglobals` to the user;
//! - its Places panel gets "Screenshots" under Pictures, where uq-screenshot saves, once: a place
//!   the user removes stays removed;
//! - its settings start from the most informative ones, once (`crate::dolphin_defaults`).

use crate::atomic::atomic_write;
use crate::paths::Paths;
use std::io;
use std::path::{Path, PathBuf};

const RESTRICTIONS: &str = "[KDE Action Restrictions]";
const TERMINAL_PANEL: &str = "action/show_terminal_panel";

/// The value of `key` in `group` (a `[header]` line), if the text sets it.
pub(crate) fn value_of(text: &str, group: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == group;
        } else if inside
            && let Some((k, v)) = t.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// `text` with `key=value` added to `group` (made when missing).
pub(crate) fn with_entry(text: &str, group: &str, key: &str, value: &str) -> String {
    let entry = format!("{key}={value}");
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    match lines.iter().position(|l| l.trim() == group) {
        Some(i) => lines.insert(i + 1, entry),
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(group.to_string());
            lines.push(entry);
        }
    }
    lines.join("\n") + "\n"
}

/// `text` without the `key=value` line in `group`; a group left empty goes too.
fn without_entry(text: &str, group: &str, key: &str, value: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == group;
        } else if inside
            && t.split_once('=')
                .is_some_and(|(k, v)| k.trim() == key && v.trim() == value)
        {
            continue;
        }
        out.push(line);
    }
    // Drop the group's header when nothing but blank lines follow it before the next group.
    let mut kept: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < out.len() {
        if out[i].trim() == group {
            let rest = out[i + 1..]
                .iter()
                .take_while(|l| !l.trim().starts_with('['));
            if rest.clone().all(|l| l.trim().is_empty()) {
                i += 1 + rest.count();
                while kept.last().is_some_and(|l| l.trim().is_empty()) {
                    kept.pop();
                }
                continue;
            }
        }
        kept.push(out[i]);
        i += 1;
    }
    if kept.is_empty() {
        String::new()
    } else {
        kept.join("\n") + "\n"
    }
}

/// `kdeglobals` text with Dolphin's Terminal panel hidden (`konsole` false) or shown again
/// (`konsole` true), or `None` when nothing should change. A value the user set is theirs: the
/// panel is only hidden while the key is missing, and only uQ's `false` is taken out.
pub fn with_terminal_panel(existing: &str, konsole: bool) -> Option<String> {
    let now = value_of(existing, RESTRICTIONS, TERMINAL_PANEL);
    match (konsole, now.as_deref()) {
        (false, None) => Some(with_entry(existing, RESTRICTIONS, TERMINAL_PANEL, "false")),
        (true, Some("false")) => Some(without_entry(
            existing,
            RESTRICTIONS,
            TERMINAL_PANEL,
            "false",
        )),
        _ => None,
    }
}

/// The Pictures folder `~/.config/user-dirs.dirs` names, else `~/Pictures`.
pub fn pictures_dir(config_home: &Path, home: &Path) -> PathBuf {
    let dirs = std::fs::read_to_string(config_home.join("user-dirs.dirs")).unwrap_or_default();
    dirs.lines()
        .filter_map(|l| l.trim().strip_prefix("XDG_PICTURES_DIR="))
        .map(|v| v.trim().trim_matches('"'))
        .map(|v| match v.strip_prefix("$HOME") {
            Some(rest) => home.join(rest.trim_start_matches('/')),
            None => PathBuf::from(v),
        })
        .find(|p| p.is_absolute())
        .unwrap_or_else(|| home.join("Pictures"))
}

/// `file://` URL of `path` as KDE writes it in `user-places.xbel` (spaces and other unsafe
/// characters percent-encoded).
fn file_url(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// `user-places.xbel` text with a "Screenshots" place for `folder`, right after the bookmark for
/// `pictures` (else before the first non-file place, else at the end), or `None` when the file
/// already has one for it or isn't a places file.
pub fn with_screenshots_place(existing: &str, pictures: &Path, folder: &Path) -> Option<String> {
    let href = file_url(folder);
    if existing.contains(&format!("href=\"{href}\"")) || !existing.contains("</xbel>") {
        return None;
    }
    let place = format!(
        " <bookmark href=\"{href}\">\n  <title>Screenshots</title>\n  <info>\n   <metadata owner=\"http://freedesktop.org\">\n    <bookmark:icon name=\"camera-photo\"/>\n   </metadata>\n  </info>\n </bookmark>\n"
    );
    let after_pictures = existing
        .find(&format!("<bookmark href=\"{}\">", file_url(pictures)))
        .and_then(|i| {
            existing[i..]
                .find("</bookmark>\n")
                .map(|j| i + j + "</bookmark>\n".len())
        });
    let at = after_pictures
        .or_else(|| {
            existing
                .match_indices(" <bookmark href=\"")
                .find(|(i, _)| !existing[i + 17..].starts_with("file://"))
                .map(|(i, _)| i)
        })
        .unwrap_or_else(|| existing.rfind("</xbel>").expect("checked above"));
    Some(format!("{}{place}{}", &existing[..at], &existing[at..]))
}

pub(crate) fn read_or_empty(path: &Path) -> io::Result<String> {
    match std::fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// Hide or show Dolphin's Terminal panel in `~/.config/kdeglobals` by whether Konsole is
/// installed. `Ok(true)` when the file changed.
pub fn sync_terminal_panel(p: &Paths, konsole: bool) -> io::Result<bool> {
    let path = crate::kdeglobals::conf_path(p);
    let existing = read_or_empty(&path)?;
    match with_terminal_panel(&existing, konsole) {
        Some(new) => atomic_write(&path, &new).map(|()| true),
        None => Ok(false),
    }
}

/// Add the Screenshots place once: when Dolphin has made its places file and the folder exists.
/// A marker in uQ's state folder records it, so a place the user removes isn't put back.
pub fn add_screenshots_place(p: &Paths) -> io::Result<bool> {
    let s = &p.startup;
    let marker = p.state_file.with_file_name("dolphin-screenshots-place");
    let places = s.data_home.join("user-places.xbel");
    let pictures = pictures_dir(&s.config_home, &s.home);
    let folder = pictures.join("Screenshots");
    if marker.exists() || !places.is_file() || !folder.is_dir() {
        return Ok(false);
    }
    let existing = std::fs::read_to_string(&places)?;
    let changed = match with_screenshots_place(&existing, &pictures, &folder) {
        Some(new) => {
            atomic_write(&places, &new)?;
            true
        }
        None => false,
    };
    atomic_write(&marker, "")?;
    Ok(changed)
}

/// Whether Konsole is installed (on PATH).
pub fn konsole_installed() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|d| d.join("konsole").is_file()))
}

/// Every step above. `Ok(true)` when any file changed. `kdeglobals` is false when app theming
/// is switched off in Settings: then `kdeglobals` is the user's alone, and the Terminal panel
/// step is skipped.
pub fn apply(p: &Paths, kdeglobals: bool) -> io::Result<bool> {
    let menu = crate::servicemenus::hide_plasma_only(p)?;
    let panel = kdeglobals && sync_terminal_panel(p, konsole_installed())?;
    let place = add_screenshots_place(p)?;
    let defaults =
        crate::dolphin_defaults::apply_once(p, crate::dolphin_defaults::dolphin_installed())?;
    Ok(menu || panel || place || defaults)
}

#[cfg(test)]
#[path = "dolphin_tests.rs"]
mod tests;
