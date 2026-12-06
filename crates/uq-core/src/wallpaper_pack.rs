//! uQ's wallpaper collection (the `uq-wallpapers` package): its manifest, and the ready-made
//! rule sets ("presets") that Settings and `uqctl wallpaper preset` offer on top of it.
//!
//! The package installs pictures under [`DIR`]: every picture once in `all/`, small previews in
//! `thumbs/`, and one folder per collection (`night/`, `winter/`, `art/`...) holding links to
//! the pictures in it, so any collection works as a slideshow folder. `collection.json` lists
//! them with their titles, authors, sources and licences.
//!
//! uQ's own drawn wallpapers come once per theme and variant (`uq/<theme>-<variant>/`), and the
//! manifest names them with [`THEME_TOKEN`] in place of that folder: the path is stored in
//! settings as it is, and [`themed`] (or the shell's `W.themed`) swaps in the theme in use, so
//! the picture follows a theme change.

use crate::settings::WallpaperRule;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

/// Where the package puts the collection; `UQ_WALLPAPERS_DIR` overrides it (tests).
pub const DIR: &str = "/usr/share/uq/wallpapers";
const MANIFEST: &str = "collection.json";
/// The most bytes of manifest read.
const MAX_MANIFEST: u64 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    /// Relative in the manifest (the id when empty), absolute after [`load`].
    #[serde(default)]
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub id: String,
    pub title: String,
    pub author: String,
    /// The page it came from, which states its licence.
    pub source: String,
    pub license: String,
    /// Relative in the manifest, absolute after [`load`].
    pub file: String,
    pub thumb: String,
    #[serde(default)]
    pub collections: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub collections: Vec<Collection>,
    pub pictures: Vec<Picture>,
}

pub fn dir() -> PathBuf {
    std::env::var_os("UQ_WALLPAPERS_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| PathBuf::from(DIR), PathBuf::from)
}

/// A plain relative path inside the collection: no `..`, not absolute.
fn inside(base: &Path, rel: &str) -> Option<String> {
    let p = Path::new(rel);
    if rel.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    base.join(p).to_str().map(str::to_owned)
}

/// The installed collection with absolute paths, or `None` when it isn't installed or can't be
/// read. Entries naming a path outside the collection are dropped.
pub fn load(base: &Path) -> Option<Manifest> {
    use std::io::Read;
    let mut text = String::new();
    std::fs::File::open(base.join(MANIFEST))
        .ok()?
        .take(MAX_MANIFEST)
        .read_to_string(&mut text)
        .ok()?;
    let mut m: Manifest = serde_json::from_str(&text).ok()?;
    m.collections.retain_mut(|c| {
        match inside(
            base,
            if c.folder.is_empty() {
                &c.id
            } else {
                &c.folder
            },
        ) {
            Some(folder) => {
                c.folder = folder;
                true
            }
            None => false,
        }
    });
    m.pictures
        .retain_mut(|p| match (inside(base, &p.file), inside(base, &p.thumb)) {
            (Some(file), Some(thumb)) => {
                p.file = file;
                p.thumb = thumb;
                true
            }
            _ => false,
        });
    Some(m)
}

/// Stands for `<theme>-<variant>` in a wallpaper path.
pub const THEME_TOKEN: &str = "{theme}";
/// The theme whose folder stands in for a theme the pack has no pictures for (user themes).
pub const FALLBACK_THEME: &str = "graphite";

/// `path` with [`THEME_TOKEN`] swapped for the theme in use. A user theme, or a theme the
/// pack has no folder for, takes [`FALLBACK_THEME`]'s in the same variant. The shell's
/// `W.themed` does the same without the folder check.
pub fn themed(path: &str, theme_id: &str, variant: &str) -> String {
    if !path.contains(THEME_TOKEN) {
        return path.to_owned();
    }
    let variant = if variant == "light" { "light" } else { "dark" };
    if !theme_id.is_empty() && !theme_id.starts_with(crate::theme::user::PREFIX) {
        let own = path.replace(THEME_TOKEN, &format!("{theme_id}-{variant}"));
        if Path::new(&own).exists() {
            return own;
        }
    }
    path.replace(THEME_TOKEN, &format!("{FALLBACK_THEME}-{variant}"))
}

/// The theme id and variant in use, from the shell's `tokens.json` under `theme_dir`;
/// Graphite dark when it can't be read.
pub fn active_theme(theme_dir: &Path) -> (String, String) {
    let v: serde_json::Value = std::fs::read_to_string(theme_dir.join("tokens.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let field = |k: &str, d: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .filter(|x| !x.is_empty())
            .unwrap_or(d)
            .to_owned()
    };
    (field("id", FALLBACK_THEME), field("variant", "dark"))
}

/// The ready-made rule sets, as `(id, name, what it does)`.
pub const PRESETS: [(&str, &str, &str); 4] = [
    (
        "time-of-day",
        "Time of day",
        "Morning, day, evening and night pictures, each at its time.",
    ),
    (
        "seasons",
        "Seasons",
        "Spring, summer, autumn and winter pictures, each in its months.",
    ),
    (
        "seasons-south",
        "Seasons (southern half of the world)",
        "The seasons for south of the equator.",
    ),
    (
        "light-dark",
        "Light and dark",
        "Day pictures with a light theme, night pictures with a dark one.",
    ),
];

fn rule(name: &str, folder: &Path) -> WallpaperRule {
    WallpaperRule {
        name: Some(name.into()),
        folder: Some(folder.to_path_buf()),
        ..WallpaperRule::default()
    }
}

fn timed(name: &str, from: &str, to: &str, folder: &Path) -> WallpaperRule {
    WallpaperRule {
        time_from: Some(from.into()),
        time_to: Some(to.into()),
        ..rule(name, folder)
    }
}

fn dated(name: &str, from: &str, to: &str, folder: &Path) -> WallpaperRule {
    WallpaperRule {
        date_from: Some(from.into()),
        date_to: Some(to.into()),
        ..rule(name, folder)
    }
}

/// The rules of preset `id` over the collection at `base`; `None` for an unknown id.
pub fn preset(id: &str, base: &Path) -> Option<Vec<WallpaperRule>> {
    let f = |c: &str| base.join(c);
    let seasons = |s: [&str; 4]| {
        vec![
            dated("Spring", "03-01", "05-31", &f(s[0])),
            dated("Summer", "06-01", "08-31", &f(s[1])),
            dated("Autumn", "09-01", "11-30", &f(s[2])),
            dated("Winter", "12-01", "02-29", &f(s[3])),
        ]
    };
    Some(match id {
        "time-of-day" => vec![
            timed("Morning", "06:00", "10:00", &f("morning")),
            timed("Day", "10:00", "17:00", &f("day")),
            timed("Evening", "17:00", "21:00", &f("evening")),
            timed("Night", "21:00", "06:00", &f("night")),
        ],
        "seasons" => seasons(["spring", "summer", "autumn", "winter"]),
        "seasons-south" => seasons(["autumn", "winter", "spring", "summer"]),
        "light-dark" => vec![
            WallpaperRule {
                state: Some("dark".into()),
                ..rule("Dark theme", &f("night"))
            },
            WallpaperRule {
                state: Some("light".into()),
                ..rule("Light theme", &f("day"))
            },
        ],
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
