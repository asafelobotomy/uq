//! `DefaultApps`: the user's terminal, file manager and text editor, for the desktop menu's
//! Open entries. The terminal is uQ's `shell.terminal` (else the first installed of
//! `terminals::FALLBACKS`, as a launch falls back to); the others are the `inode/directory` and `text/plain` defaults in `mimeapps.list`,
//! the user's file before the system's. Each is `{id, name, icon}`, or null when none is set or
//! its desktop entry is missing, hidden, not an app, or its `TryExec` isn't installed. Nothing
//! here launches anything: the shell launches an id through `Launch`.

use super::desktop_entry::{Dirs, binary_exists, clean_display, read_entry};
use super::uqd::Link;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use uq_core::mimeapps;
use uq_core::settings::valid_pinned_id;
use uq_core::terminals;

const MAX_NAME: usize = 64;

/// `{id, name, icon}` for a launchable desktop entry, else null.
pub(crate) fn app(dirs: &Dirs, id: &str) -> Value {
    if !valid_pinned_id(id) {
        return Value::Null;
    }
    let Some(path) = dirs.find(id) else {
        return Value::Null;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Value::Null;
    };
    let e = read_entry(&text);
    if e.hidden
        || e.exec.is_none()
        || e.kind.as_deref().is_some_and(|k| k != "Application")
        || e.try_exec.as_deref().is_some_and(|t| !binary_exists(t))
    {
        return Value::Null;
    }
    let fallback = id.strip_suffix(".desktop").unwrap_or(id);
    let name = clean_display(e.name.as_deref().unwrap_or(fallback), MAX_NAME);
    let name = if name.trim().is_empty() {
        clean_display(fallback, MAX_NAME)
    } else {
        name
    };
    json!({ "id": id, "name": name, "icon": e.icon.unwrap_or_default() })
}

/// The terminal to open: the configured one when it can be launched, else the first of the
/// fallbacks that can, as `{id, name, icon}`; null when none can.
fn terminal_app(dirs: &Dirs, terminal: Option<&str>) -> Value {
    terminal
        .map(|t| app(dirs, t))
        .filter(|v| !v.is_null())
        .or_else(|| {
            terminals::FALLBACKS
                .into_iter()
                .map(|t| app(dirs, t.desktop_id))
                .find(|v| !v.is_null())
        })
        .unwrap_or(Value::Null)
}

/// The desktop id of the terminal to open (see [`terminal_app`]), for `uqctl launch --terminal`.
pub(crate) fn terminal_id(dirs: &Dirs, terminal: Option<&str>) -> Option<String> {
    terminal_app(dirs, terminal)["id"]
        .as_str()
        .map(str::to_string)
}

/// The reply for these app folders, configured terminal and `mimeapps.list` files.
pub fn resolve(dirs: &Dirs, terminal: Option<&str>, user: &Path, system: &[PathBuf]) -> Value {
    let term = terminal_app(dirs, terminal);
    let by_mime = |mime| {
        mimeapps::lookup(user, system, mime)
            .map(|id| app(dirs, &id))
            .unwrap_or(Value::Null)
    };
    json!({
        "terminal": term,
        "files": by_mime("inode/directory"),
        "text": by_mime("text/plain"),
    })
}

/// The bridge's `DefaultApps` call (no arguments).
pub fn default_apps(link: &Link, args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err("DefaultApps takes no arguments".into());
    }
    let terminal = link
        .settings_rx()
        .borrow()
        .as_ref()
        .and_then(|s| s.shell.terminal.clone());
    Ok(resolve(
        &Dirs::from_env(),
        terminal.as_deref(),
        &mimeapps::user_file(),
        &mimeapps::system_files(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = "[Desktop Entry]\nType=Application\n";

    fn setup(files: &[(&str, &str)], user: &str) -> (tempfile::TempDir, Dirs, PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let apps = t.path().join("applications");
        std::fs::create_dir_all(&apps).unwrap();
        for (name, text) in files {
            std::fs::write(apps.join(name), text).unwrap();
        }
        let list = t.path().join("mimeapps.list");
        std::fs::write(&list, user).unwrap();
        (t, Dirs::new(None, vec![apps]), list)
    }

    #[test]
    fn resolves_names_and_icons() {
        let (_t, dirs, list) = setup(
            &[
                (
                    "foot.desktop",
                    &format!("{APP}Name=Foot\nIcon=foot\nExec=foot\n"),
                ),
                (
                    "org.gnome.Nautilus.desktop",
                    &format!("{APP}Name=Files\nIcon=org.gnome.Nautilus\nExec=nautilus %U\n"),
                ),
                (
                    "org.kde.kate.desktop",
                    &format!("{APP}Name=Kate\nExec=kate %U\n"),
                ),
            ],
            "[Default Applications]\ninode/directory=org.gnome.Nautilus.desktop;\ntext/plain=org.kde.kate.desktop\n",
        );
        let v = resolve(&dirs, Some("foot.desktop"), &list, &[]);
        assert_eq!(
            v["terminal"],
            json!({"id": "foot.desktop", "name": "Foot", "icon": "foot"})
        );
        assert_eq!(v["files"]["name"], "Files");
        assert_eq!(v["files"]["icon"], "org.gnome.Nautilus");
        assert_eq!(
            v["text"],
            json!({"id": "org.kde.kate.desktop", "name": "Kate", "icon": ""})
        );
    }

    #[test]
    fn unset_or_broken_defaults_are_null() {
        let (_t, dirs, list) = setup(
            &[
                (
                    "hidden.desktop",
                    &format!("{APP}Name=H\nExec=h\nHidden=true\n"),
                ),
                (
                    "link.desktop",
                    "[Desktop Entry]\nType=Link\nName=L\nURL=x\n",
                ),
                (
                    "gone.desktop",
                    &format!("{APP}Name=G\nExec=g\nTryExec=/nonexistent/uq-test\n"),
                ),
            ],
            "[Default Applications]\ninode/directory=hidden.desktop\ntext/plain=link.desktop\n",
        );
        let v = resolve(&dirs, Some("gone.desktop"), &list, &[]);
        assert_eq!(v, json!({"terminal": null, "files": null, "text": null}));
        let v = resolve(&dirs, Some("../etc/passwd"), &list, &[]);
        assert!(v["terminal"].is_null());
    }

    #[test]
    fn terminal_falls_back_to_the_first_installed_in_order() {
        let (_t, dirs, list) = setup(
            &[(
                "kitty.desktop",
                &format!("{APP}Name=kitty\nIcon=kitty\nExec=kitty\n"),
            )],
            "",
        );
        assert_eq!(
            resolve(&dirs, None, &list, &[])["terminal"]["id"],
            "kitty.desktop"
        );
        assert_eq!(
            resolve(&dirs, Some("missing.desktop"), &list, &[])["terminal"]["id"],
            "kitty.desktop"
        );
        let (_t, dirs, list) = setup(
            &[
                (
                    "kitty.desktop",
                    &format!("{APP}Name=kitty\nIcon=kitty\nExec=kitty\n"),
                ),
                (
                    "org.kyko.Kyko.desktop",
                    &format!("{APP}Name=kyko\nIcon=org.kyko.Kyko\nExec=kyko\n"),
                ),
            ],
            "",
        );
        assert_eq!(
            resolve(&dirs, None, &list, &[])["terminal"]["id"],
            "org.kyko.Kyko.desktop"
        );
        let (_t, dirs, list) = setup(
            &[
                (
                    "xterm.desktop",
                    &format!(
                        "{APP}Name=XTerm
Exec=xterm
"
                    ),
                ),
                (
                    "foot.desktop",
                    &format!(
                        "{APP}Name=Foot
Exec=foot
"
                    ),
                ),
            ],
            "",
        );
        assert_eq!(
            resolve(&dirs, None, &list, &[])["terminal"]["id"],
            "foot.desktop"
        );
    }

    #[test]
    fn terminal_id_is_the_chosen_one_else_a_fallback() {
        let (_t, dirs, list) = setup(
            &[
                (
                    "foot.desktop",
                    "[Desktop Entry]\nType=Application\nName=Foot\nExec=foot\n",
                ),
                (
                    "kitty.desktop",
                    "[Desktop Entry]\nType=Application\nName=Kitty\nExec=kitty\n",
                ),
            ],
            "",
        );
        let _ = list;
        assert_eq!(
            terminal_id(&dirs, Some("foot.desktop")).as_deref(),
            Some("foot.desktop")
        );
        assert_eq!(terminal_id(&dirs, None).as_deref(), Some("kitty.desktop"));
        assert_eq!(
            terminal_id(&dirs, Some("gone.desktop")).as_deref(),
            Some("kitty.desktop")
        );
        let (_e, empty, _) = setup(&[], "");
        assert_eq!(terminal_id(&empty, None), None);
    }
}
