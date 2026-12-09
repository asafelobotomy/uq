//! Let Flatpak apps read uQ's theme: read-only access to the theme files, as a global override.
//!
//! A Flatpak app sees none of `~/.config` or `~/.local/state`, so GTK, libadwaita and KDE apps
//! installed from Flathub stayed on their stock look. Flatpak's own way to fix that is an
//! override; uqd keeps uQ's entries in the user's global one (`~/.local/share/flatpak/overrides/
//! global`, the file `flatpak override --user` writes). Only the read-only `filesystems` entries
//! uQ needs are added: anything else in the file, and any access the user granted or denied
//! themselves, is kept; so is the Qt platform theme ([`ENV`]) unless the user set one. Dark or light, the accent
//! colour and Reduce motion reach Flatpak and Electron apps through the Settings portal, which
//! uqd serves itself (`uqd/src/settings_portal.rs`).

use crate::atomic::atomic_write;
use crate::paths::Paths;
use std::path::{Path, PathBuf};

/// `~/.local/share/flatpak/overrides/global`, next to `~/.local/share/uq`.
pub fn global_override_path(p: &Paths) -> PathBuf {
    p.user_themes_dir
        .parent()
        .and_then(Path::parent)
        .expect("user themes dir is <data>/uq/themes")
        .join("flatpak/overrides/global")
}

/// `path` as Flatpak's `filesystems` names it: `~/rel` inside `home`, absolute otherwise.
fn fs_entry(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rel) => format!("~/{}:ro", rel.display()),
        None => format!("{}:ro", path.display()),
    }
}

/// The read-only `filesystems` entries uQ's theme needs: the GTK css (which imports the rendered
/// theme), kdeglobals and the folder that holds the rendered theme. The folder
/// above `theme/`, not `theme/` itself: uqd swaps in a new `theme/` on every change
/// ([`crate::atomic::atomic_replace_dir`]), and a Flatpak app granted `theme/` keeps seeing the
/// old, deleted one until it restarts.
pub fn wanted_entries(p: &Paths, home: Option<&Path>) -> Vec<String> {
    let mut v: Vec<String> = ["gtk-3.0", "gtk-4.0", "kdeglobals"]
        .iter()
        .map(|f| format!("xdg-config/{f}:ro"))
        .collect();
    v.push(fs_entry(p.theme_dir.parent().unwrap_or(&p.theme_dir), home));
    v
}

/// Entries older uQ versions added and that now do harm or nothing: `theme/` itself (see
/// [`wanted_entries`]) and Kvantum's config, which uQ no longer themes. Only the exact text uQ
/// wrote is taken out.
pub fn retired_entries(p: &Paths, home: Option<&Path>) -> Vec<String> {
    vec![
        fs_entry(&p.theme_dir, home),
        "xdg-config/Kvantum:ro".to_string(),
    ]
}

/// The path an entry grants, without its `:ro`/`:rw`/`:create` suffix or a leading `!`.
fn entry_path(e: &str) -> &str {
    let e = e.trim().trim_start_matches('!');
    e.rsplit_once(':')
        .filter(|(_, m)| matches!(*m, "ro" | "rw" | "create"))
        .map_or(e, |(p, _)| p)
}

/// `existing` with `wanted` in `[Context] filesystems=` and without `retired`, or `None` when
/// nothing changes. An entry already there for the same path (granted another way, or denied with
/// `!`) is the user's choice and is kept as it is.
pub fn with_entries(existing: &str, wanted: &[String], retired: &[String]) -> Option<String> {
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    let mut group = String::new();
    let mut ctx_at = None;
    let mut fs_at = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            group = t.to_string();
            if group == "[Context]" && ctx_at.is_none() {
                ctx_at = Some(i);
            }
        } else if group == "[Context]"
            && t.split_once('=').map(|(k, _)| k.trim()) == Some("filesystems")
        {
            fs_at = Some(i);
        }
    }
    let current: Vec<String> = fs_at
        .and_then(|i| lines[i].split_once('=').map(|(_, v)| v.to_string()))
        .unwrap_or_default()
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let mut all: Vec<String> = current
        .iter()
        .filter(|c| !retired.contains(c))
        .cloned()
        .collect();
    for w in wanted {
        if !all.iter().any(|c| entry_path(c) == entry_path(w)) {
            all.push(w.clone());
        }
    }
    if all == current {
        return None;
    }
    let line = format!("filesystems={};", all.join(";"));
    match (fs_at, ctx_at) {
        (Some(i), _) => lines[i] = line,
        (None, Some(i)) => lines.insert(i + 1, line),
        (None, None) => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push("[Context]".into());
            lines.push(line);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Some(out)
}

/// The environment uQ gives every Flatpak app: Qt apps on the KDE runtimes use the `kde`
/// platform theme (plasma-integration, which those runtimes ship), so they read uQ's colours,
/// fonts and icons from the `kdeglobals` granted above, as Qt apps outside Flatpak do (base.lua).
/// Without it they pick the portal's theme, which knows only dark or light.
pub const ENV: [(&str, &str); 1] = [("QT_QPA_PLATFORMTHEME", "kde")];

/// `existing` with each of `env` in `[Environment]`, or `None` when nothing changes. A variable
/// the file already sets (to anything, even empty) is the user's choice and is kept.
pub fn with_env(existing: &str, env: &[(&str, &str)]) -> Option<String> {
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    let mut group = String::new();
    let mut env_at = None;
    let mut set: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            group = t.to_string();
            if group == "[Environment]" {
                env_at = Some(i);
            }
        } else if group == "[Environment]"
            && let Some((k, _)) = t.split_once('=')
        {
            set.push(k.trim().to_string());
            env_at = Some(i);
        }
    }
    let add: Vec<String> = env
        .iter()
        .filter(|(k, _)| !set.iter().any(|s| s == k))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    if add.is_empty() {
        return None;
    }
    match env_at {
        Some(i) => {
            for (n, l) in add.into_iter().enumerate() {
                lines.insert(i + 1 + n, l);
            }
        }
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push("[Environment]".into());
            lines.extend(add);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Some(out)
}

/// Whether `flatpak` is on PATH.
fn flatpak_installed() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|d| d.join("flatpak").is_file()))
}

/// Add uQ's entries to the global Flatpak override when Flatpak is installed. `Ok(true)` when
/// the file changed.
pub fn sync(p: &Paths) -> std::io::Result<bool> {
    if !flatpak_installed() {
        return Ok(false);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    sync_at(
        &global_override_path(p),
        &wanted_entries(p, home.as_deref()),
        &retired_entries(p, home.as_deref()),
    )
}

fn sync_at(path: &Path, wanted: &[String], retired: &[String]) -> std::io::Result<bool> {
    let existing = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let entries = with_entries(&existing, wanted, retired);
    let text = entries.as_deref().unwrap_or(&existing);
    match with_env(text, &ENV).or(entries) {
        Some(new) => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            atomic_write(path, &new).map(|()| true)
        }
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted() -> Vec<String> {
        vec![
            "xdg-config/gtk-3.0:ro".into(),
            "~/.local/state/uq:ro".into(),
        ]
    }

    fn retired() -> Vec<String> {
        vec!["~/.local/state/uq/theme:ro".into()]
    }

    #[test]
    fn creates_the_context_group() {
        assert_eq!(
            with_entries("", &wanted(), &retired()).unwrap(),
            "[Context]\nfilesystems=xdg-config/gtk-3.0:ro;~/.local/state/uq:ro;\n"
        );
    }

    #[test]
    fn adds_to_existing_entries_and_keeps_the_rest() {
        let old = "[Context]\nsockets=wayland;\nfilesystems=~/Games;\n\n[Environment]\nFOO=1\n";
        let new = with_entries(old, &wanted(), &retired()).unwrap();
        assert_eq!(
            new,
            "[Context]\nsockets=wayland;\nfilesystems=~/Games;xdg-config/gtk-3.0:ro;~/.local/state/uq:ro;\n\n[Environment]\nFOO=1\n"
        );
        assert_eq!(
            with_entries(&new, &wanted(), &retired()),
            None,
            "second pass is a no-op"
        );
    }

    #[test]
    fn keeps_what_the_user_chose_for_the_same_path() {
        let old = "[Context]\nfilesystems=!xdg-config/gtk-3.0;~/.local/state/uq:rw;\n";
        assert_eq!(with_entries(old, &wanted(), &retired()), None);
    }

    #[test]
    fn swaps_the_old_theme_folder_entry_for_its_parent() {
        let old = "[Context]\nfilesystems=xdg-config/gtk-3.0:ro;~/.local/state/uq/theme:ro;~/x;\n";
        assert_eq!(
            with_entries(old, &wanted(), &retired()).unwrap(),
            "[Context]\nfilesystems=xdg-config/gtk-3.0:ro;~/x;~/.local/state/uq:ro;\n"
        );
        let theirs = "[Context]\nfilesystems=~/.local/state/uq/theme:rw;\n";
        assert!(
            with_entries(theirs, &wanted(), &retired())
                .unwrap()
                .contains("uq/theme:rw;"),
            "a grant the user wrote themselves is kept"
        );
    }

    #[test]
    fn kvantums_config_is_no_longer_granted() {
        let p = Paths::under(Path::new("/home/a"));
        let home = Some(Path::new("/home/a"));
        let wanted = wanted_entries(&p, home);
        assert!(wanted.iter().all(|e| !e.contains("Kvantum")), "{wanted:?}");
        let old = "[Context]\nfilesystems=xdg-config/Kvantum:ro;xdg-config/Kvantum/x:ro;\n";
        let new = with_entries(old, &wanted, &retired_entries(&p, home)).unwrap();
        assert!(!new.contains("xdg-config/Kvantum:ro"), "{new}");
        assert!(new.contains("xdg-config/Kvantum/x:ro"), "{new}");
    }

    #[test]
    fn env_adds_the_qt_platform_theme_once_and_keeps_the_users() {
        let new = with_env("[Context]\nfilesystems=~/x;\n", &ENV).unwrap();
        assert_eq!(
            new,
            "[Context]\nfilesystems=~/x;\n\n[Environment]\nQT_QPA_PLATFORMTHEME=kde\n"
        );
        assert_eq!(with_env(&new, &ENV), None, "second pass");
        let theirs = "[Environment]\nFOO=1\nQT_QPA_PLATFORMTHEME=gtk3\n";
        assert_eq!(with_env(theirs, &ENV), None, "their own value is kept");
        assert_eq!(
            with_env("[Environment]\nFOO=1\n\n[Context]\nx=1\n", &ENV).unwrap(),
            "[Environment]\nFOO=1\nQT_QPA_PLATFORMTHEME=kde\n\n[Context]\nx=1\n"
        );
    }

    #[test]
    fn theme_dir_is_named_from_home() {
        assert_eq!(
            fs_entry(
                Path::new("/home/a/.local/state/uq/theme"),
                Some(Path::new("/home/a"))
            ),
            "~/.local/state/uq/theme:ro"
        );
        assert_eq!(
            fs_entry(Path::new("/srv/uq/theme"), Some(Path::new("/home/a"))),
            "/srv/uq/theme:ro"
        );
    }

    #[test]
    fn sync_writes_the_file() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("flatpak/overrides/global");
        assert!(sync_at(&f, &wanted(), &retired()).unwrap());
        assert!(!sync_at(&f, &wanted(), &retired()).unwrap());
        assert!(
            std::fs::read_to_string(&f)
                .unwrap()
                .contains("xdg-config/gtk-3.0:ro")
        );
    }
}
