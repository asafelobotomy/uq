//! Icon themes that follow the uQ theme. An icon theme may ship one folder per uQ theme and
//! variant, named `<theme>-<uQ theme id>-<variant>` (uQ's own packs: `uQ-Ring-matcha-light`).
//! When the chosen icon theme has one for the active uQ theme, that folder is used, so the icons
//! take the theme's colours and change with it. uQ's packs (`uQ-*`) fall back to their Graphite
//! folder for a theme they have none for (a user theme), in the right variant.

use std::path::{Path, PathBuf};

/// The folders icon themes are installed in: the user's, the legacy `~/.icons`, and every
/// `icons` folder of `XDG_DATA_DIRS` (`/usr/local/share` and `/usr/share` when it is unset).
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"));
        dirs.push(data.join("icons"));
        dirs.push(home.join(".icons"));
    }
    let shared = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    for d in shared
        .split(':')
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        let icons = d.join("icons");
        if !dirs.contains(&icons) {
            dirs.push(icons);
        }
    }
    dirs
}

fn installed(dirs: &[PathBuf], name: &str) -> bool {
    dirs.iter()
        .any(|d| d.join(name).join("index.theme").is_file())
}

/// The folder to use for icon theme `name` under uQ theme `theme_id` in `variant`
/// (`dark`/`light`): its follow-the-theme folder when installed, else `name` itself.
pub fn resolve(name: &str, theme_id: &str, variant: &str, dirs: &[PathBuf]) -> String {
    let mut tries = vec![format!("{name}-{theme_id}-{variant}")];
    if name.starts_with("uQ-") {
        tries.push(format!("{name}-graphite-{variant}"));
    }
    tries
        .into_iter()
        .find(|t| crate::settings::valid_theme_name(t) && installed(dirs, t))
        .unwrap_or_else(|| name.to_owned())
}

/// Whether the icon theme folder at `path` asks to be left out of theme lists
/// (`Hidden=true` in its `index.theme`, as the freedesktop icon theme spec has it).
pub fn hidden(path: &Path) -> bool {
    std::fs::read_to_string(path.join("index.theme")).is_ok_and(|t| {
        t.lines()
            .any(|l| l.trim().eq_ignore_ascii_case("hidden=true"))
    })
}

#[cfg(test)]
mod tests;
