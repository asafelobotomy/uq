//! Dolphin's right-click menu on uQ. uQ ships "Set as wallpaper" (`packaging/kio/`), but Plasma's
//! own "Set as Wallpaper" submenu (plasma-workspace's `wallpaperfileitemaction` plugin, installed
//! with plasma-integration) shows beside it and only works with plasmashell running, which uQ
//! doesn't. uqd hides that plugin in `~/.config/kservicemenurc` (`[Show]`, the list Dolphin's
//! Configure › Context Menu edits) when it applies a theme, but only while the key is missing:
//! a choice made in Dolphin is kept, and so is the rest of the file.

use crate::atomic::atomic_write;
use crate::paths::Paths;
use std::path::PathBuf;

/// Plasma's wallpaper plugin, as `kservicemenurc` names it.
pub const PLASMA_WALLPAPER: &str = "wallpaperfileitemaction";

/// `~/.config/kservicemenurc`, next to `~/.config/hypr`.
pub fn conf_path(p: &Paths) -> PathBuf {
    p.hypr_dir
        .parent()
        .expect("hypr dir has a parent")
        .join("kservicemenurc")
}

/// `existing` with `<PLASMA_WALLPAPER>=false` in its `[Show]` group, or `None` when the file
/// already says anything about it.
pub fn with_plasma_wallpaper_hidden(existing: &str) -> Option<String> {
    let mut in_show = false;
    for line in existing.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_show = t == "[Show]";
        } else if in_show && t.split('=').next().map(str::trim) == Some(PLASMA_WALLPAPER) {
            return None;
        }
    }
    let entry = format!("{PLASMA_WALLPAPER}=false");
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

/// Hide Plasma's wallpaper submenu unless `kservicemenurc` already names it. `Ok(true)` when the
/// file changed; a missing file is created (one key, harmless where the plugin isn't installed).
pub fn hide_plasma_wallpaper(p: &Paths) -> std::io::Result<bool> {
    let path = conf_path(p);
    let existing = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    match with_plasma_wallpaper_hidden(&existing) {
        Some(new) => atomic_write(&path, &new).map(|()| true),
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_key_to_a_new_file() {
        assert_eq!(
            with_plasma_wallpaper_hidden("").as_deref(),
            Some("[Show]\nwallpaperfileitemaction=false\n")
        );
    }

    #[test]
    fn adds_the_key_to_an_existing_show_group_and_keeps_the_rest() {
        let had = "[General]\nx=1\n\n[Show]\ntagsfileitemaction=false\n";
        assert_eq!(
            with_plasma_wallpaper_hidden(had).as_deref(),
            Some(
                "[General]\nx=1\n\n[Show]\nwallpaperfileitemaction=false\ntagsfileitemaction=false\n"
            )
        );
        assert_eq!(
            with_plasma_wallpaper_hidden("[General]\nx=1").as_deref(),
            Some("[General]\nx=1\n\n[Show]\nwallpaperfileitemaction=false\n")
        );
    }

    #[test]
    fn a_choice_made_in_dolphin_is_kept() {
        for had in [
            "[Show]\nwallpaperfileitemaction=true\n",
            "[Show]\nwallpaperfileitemaction = false\n",
        ] {
            assert_eq!(with_plasma_wallpaper_hidden(had), None, "{had}");
        }
        // The same key in another group is not the menu's.
        assert!(with_plasma_wallpaper_hidden("[Other]\nwallpaperfileitemaction=true\n").is_some());
    }
}
