//! Dolphin's right-click menu on uQ. uQ ships "Set as wallpaper" (`packaging/kio/`), but Plasma's
//! own "Set as Wallpaper" submenu (plasma-workspace's `wallpaperfileitemaction` plugin, installed
//! with plasma-integration) shows beside it and only works with plasmashell running, which uQ
//! doesn't. The "Activities" submenu (`kactivitymanagerd_fileitem_linking_plugin`) is Plasma's
//! too: uQ has no activities, so it links files to nothing. uqd hides both in
//! `~/.config/kservicemenurc` (`[Show]`, the list Dolphin's Configure › Context Menu edits) when
//! it applies a theme, but only while each key is missing: a choice made in Dolphin is kept, and
//! so is the rest of the file.

use crate::atomic::atomic_write;
use crate::paths::Paths;
use std::path::PathBuf;

/// Plasma's wallpaper plugin, as `kservicemenurc` names it.
pub const PLASMA_WALLPAPER: &str = "wallpaperfileitemaction";
/// Plasma's activities plugin ("Activities" in the menu).
pub const PLASMA_ACTIVITIES: &str = "kactivitymanagerd_fileitem_linking_plugin";
/// The menu plugins that only work inside Plasma.
pub const PLASMA_ONLY: [&str; 2] = [PLASMA_WALLPAPER, PLASMA_ACTIVITIES];

/// `~/.config/kservicemenurc`, next to `~/.config/hypr`.
pub fn conf_path(p: &Paths) -> PathBuf {
    p.hypr_dir
        .parent()
        .expect("hypr dir has a parent")
        .join("kservicemenurc")
}

/// `existing` with `<plugin>=false` in its `[Show]` group, or `None` when the file already says
/// anything about it.
pub fn with_hidden(existing: &str, plugin: &str) -> Option<String> {
    let mut in_show = false;
    for line in existing.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_show = t == "[Show]";
        } else if in_show && t.split('=').next().map(str::trim) == Some(plugin) {
            return None;
        }
    }
    let entry = format!("{plugin}=false");
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    match lines.iter().position(|l| l.trim() == "[Show]") {
        Some(i) => lines.insert(i + 1, entry),
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push("[Show]".into());
            lines.push(entry);
        }
    }
    Some(lines.join("\n") + "\n")
}

/// Hide Plasma's own submenus (`PLASMA_ONLY`) unless `kservicemenurc` already names them.
/// `Ok(true)` when the file changed; a missing file is created (harmless keys where the plugins
/// aren't installed).
pub fn hide_plasma_only(p: &Paths) -> std::io::Result<bool> {
    let path = conf_path(p);
    let existing = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut text = existing.clone();
    for plugin in PLASMA_ONLY {
        if let Some(new) = with_hidden(&text, plugin) {
            text = new;
        }
    }
    if text == existing {
        return Ok(false);
    }
    atomic_write(&path, &text).map(|()| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_key_to_a_new_file() {
        assert_eq!(
            with_hidden("", PLASMA_WALLPAPER).as_deref(),
            Some("[Show]\nwallpaperfileitemaction=false\n")
        );
    }

    #[test]
    fn adds_the_key_to_an_existing_show_group_and_keeps_the_rest() {
        let had = "[General]\nx=1\n\n[Show]\ntagsfileitemaction=false\n";
        assert_eq!(
            with_hidden(had, PLASMA_WALLPAPER).as_deref(),
            Some(
                "[General]\nx=1\n\n[Show]\nwallpaperfileitemaction=false\ntagsfileitemaction=false\n"
            )
        );
        assert_eq!(
            with_hidden("[General]\nx=1", PLASMA_WALLPAPER).as_deref(),
            Some("[General]\nx=1\n\n[Show]\nwallpaperfileitemaction=false\n")
        );
    }

    #[test]
    fn a_choice_made_in_dolphin_is_kept() {
        for had in [
            "[Show]\nwallpaperfileitemaction=true\n",
            "[Show]\nwallpaperfileitemaction = false\n",
        ] {
            assert_eq!(with_hidden(had, PLASMA_WALLPAPER), None, "{had}");
        }
        // The same key in another group is not the menu's.
        assert!(with_hidden("[Other]\nwallpaperfileitemaction=true\n", PLASMA_WALLPAPER).is_some());
    }
}
