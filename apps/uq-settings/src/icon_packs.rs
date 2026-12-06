//! The icon pack gallery on Appearance › Cursor and icons: popular packs Bindle installs (its
//! `icons-*` modules, Bindle 0.1.84+), each with its licence. Tango is the one in the public
//! domain (CC0-like); the owner chose to offer the popular free-licence packs too, marked as such.
//!
//! A pack counts as installed when any of its folders is: `stem` itself or `stem-<variant>`
//! (Papirus-Dark, Colloid-Purple-Light…), so no variant list is kept here.
//!
//! uQ's own packs (`uQ-Ring`, `uQ-Island`, `uQ-Line`, the `uq-icons` package) come first. They
//! are drawn in every uQ theme's colours and follow the theme ([`uq_core::icon_follow`]): their
//! samples come from the folder for the active theme.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use uq_core::settings::valid_theme_name;

/// One pack in the gallery.
pub struct Pack {
    /// The gallery's id; Bindle's module is `icons-<id>`.
    pub id: &'static str,
    pub name: &'static str,
    /// Its folder name under an icons folder, and the start of each variant's.
    pub stem: &'static str,
    pub licence: &'static str,
    /// Public domain or CC0: free to use for anything, with no conditions.
    pub cc0: bool,
    pub blurb: &'static str,
}

/// The packs, in the order the gallery shows them. Bindle's catalog/arch/icons.toml lists the
/// same ids.
pub const PACKS: &[Pack] = &[
    Pack {
        id: "uq-ring",
        name: "uQ Ring",
        stem: "uQ-Ring",
        licence: "CC0 1.0",
        cc0: true,
        blurb: "uQ's own: every app in the uQ mark's ring, in your theme's colours.",
    },
    Pack {
        id: "uq-island",
        name: "uQ Island",
        stem: "uQ-Island",
        licence: "CC0 1.0",
        cc0: true,
        blurb: "uQ's own: rounded tiles like the bar's islands, in your theme's colours.",
    },
    Pack {
        id: "uq-line",
        name: "uQ Line",
        stem: "uQ-Line",
        licence: "CC0 1.0",
        cc0: true,
        blurb: "uQ's own: quiet line icons in your theme's text colour.",
    },
    Pack {
        id: "papirus",
        name: "Papirus",
        stem: "Papirus",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Flat and colourful, with thousands of app icons.",
    },
    Pack {
        id: "breeze",
        name: "Breeze",
        stem: "breeze",
        licence: "LGPL",
        cc0: false,
        blurb: "KDE Plasma's clean, flat icons.",
    },
    Pack {
        id: "adwaita",
        name: "Adwaita",
        stem: "Adwaita",
        licence: "CC-BY-SA or LGPL",
        cc0: false,
        blurb: "GNOME's own icons.",
    },
    Pack {
        id: "tela-circle",
        name: "Tela Circle",
        stem: "Tela-circle",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Colourful app icons on circles.",
    },
    Pack {
        id: "tango",
        name: "Tango",
        stem: "Tango",
        licence: "Public domain",
        cc0: true,
        blurb: "The classic freedesktop icons. Apps it lacks keep their own.",
    },
    Pack {
        id: "colloid",
        name: "Colloid",
        stem: "Colloid",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Soft, rounded icons in many accent colours.",
    },
    Pack {
        id: "qogir",
        name: "Qogir",
        stem: "Qogir",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Flat, modern icons with light and dark folders.",
    },
    Pack {
        id: "whitesur",
        name: "WhiteSur",
        stem: "WhiteSur",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Rounded-square icons in a macOS style.",
    },
    Pack {
        id: "kora",
        name: "Kora",
        stem: "kora",
        licence: "GPL-3.0",
        cc0: false,
        blurb: "Bright, detailed icons with a soft 3D look.",
    },
];

/// The pack with this id.
pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.id == id)
}

/// Bindle's arguments that install the pack: exactly its module, kept in the saved selection.
pub fn install_args(pack: &Pack) -> Vec<String> {
    [
        "apply",
        "--only",
        "--with",
        &format!("icons-{}", pack.id),
        "--yes",
    ]
    .map(String::from)
    .to_vec()
}

/// The sample icons each installed pack shows, each a list of names to try in turn.
const SAMPLES: &[&[&str]] = &[
    &["folder"],
    &["user-home"],
    &["utilities-terminal"],
    &["internet-web-browser", "web-browser"],
    &["accessories-text-editor", "text-editor"],
    &["preferences-system", "preferences-desktop"],
];

/// Whether folder `name` belongs to the pack with folder stem `stem`.
fn is_variant(stem: &str, name: &str) -> bool {
    name == stem
        || name
            .strip_prefix(stem)
            .is_some_and(|rest| rest.starts_with('-') && rest.len() > 1)
}

/// The installed folders of the pack (an icon theme: `index.theme` inside), sorted, each once.
fn variants(stem: &str, dirs: &[PathBuf]) -> Vec<String> {
    let mut found: Vec<String> = dirs
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flat_map(|rd| rd.flatten())
        .filter_map(|e| e.file_name().into_string().ok().map(|n| (n, e.path())))
        .filter(|(n, p)| {
            is_variant(stem, n) && valid_theme_name(n) && p.join("index.theme").is_file()
        })
        .map(|(n, _)| n)
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The folder to use for a light or dark theme: `stem-dark`/`-Dark` (or light) where there is
/// one, else the stem's own, else the first.
pub fn preferred(stem: &str, variants: &[String], dark: bool) -> Option<String> {
    let want = if dark { "dark" } else { "light" };
    let by = |n: &String| {
        n.len() == stem.len() + 1 + want.len() && n[stem.len() + 1..].eq_ignore_ascii_case(want)
    };
    variants
        .iter()
        .find(|n| is_variant(stem, n) && n.len() > stem.len() && by(n))
        .or_else(|| variants.iter().find(|n| n.as_str() == stem))
        .or_else(|| variants.first())
        .cloned()
}

/// `Directories=` of a theme's `index.theme`, larger sizes first and `scalable` before them, so
/// the first match is the sharpest.
fn icon_folders(theme: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(theme.join("index.theme")) else {
        return vec![];
    };
    let mut list: Vec<String> = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Directories="))
        .map(|d| {
            d.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    // "48x48/apps", "apps/48", "scalable/places", "places@2x/32"…: 48 and scalable suit a tile.
    let rank = |d: &String| {
        let size: u32 = d
            .split(['/', 'x', '@'])
            .find_map(|p| p.parse().ok())
            .unwrap_or(0);
        if d.contains("scalable") {
            0
        } else if size >= 48 {
            1 + size.abs_diff(48)
        } else {
            1000 - size
        }
    };
    list.sort_by_key(rank);
    list
}

/// The file of icon `name` in the theme folder `theme`, if it has one of its own.
fn icon_file(theme: &Path, folders: &[String], name: &str) -> Option<PathBuf> {
    folders.iter().find_map(|f| {
        ["svg", "png"]
            .iter()
            .map(|ext| theme.join(f).join(format!("{name}.{ext}")))
            .find(|p| p.is_file())
    })
}

/// Up to six sample icon files of the installed folder `name`, as `file://` URLs.
fn samples(name: &str, dirs: &[PathBuf]) -> Vec<String> {
    let Some(theme) = dirs
        .iter()
        .map(|d| d.join(name))
        .find(|p| p.join("index.theme").is_file())
    else {
        return vec![];
    };
    let folders = icon_folders(&theme);
    SAMPLES
        .iter()
        .filter_map(|names| names.iter().find_map(|n| icon_file(&theme, &folders, n)))
        .map(|p| format!("file://{}", p.display()))
        .collect()
}

/// Whether the pack is one of uQ's own, which follow the uQ theme.
pub fn follows_theme(pack: &Pack) -> bool {
    pack.stem.starts_with("uQ-")
}

/// `[{id, name, licence, cc0, blurb, variants, preferred, samples}]` for the page, for uQ
/// theme `theme` in its dark or light variant.
pub fn gallery(dirs: &[PathBuf], theme: &str, dark: bool) -> Value {
    Value::Array(
        PACKS
            .iter()
            .map(|p| {
                let variants = variants(p.stem, dirs);
                let preferred = preferred(p.stem, &variants, dark);
                let variant = if dark { "dark" } else { "light" };
                let samples = preferred
                    .as_deref()
                    .map(|n| match follows_theme(p) {
                        true => uq_core::icon_follow::resolve(n, theme, variant, dirs),
                        false => n.to_owned(),
                    })
                    .map(|n| samples(&n, dirs))
                    .unwrap_or_default();
                json!({
                    "id": p.id,
                    "name": p.name,
                    "licence": p.licence,
                    "cc0": p.cc0,
                    "blurb": p.blurb,
                    "variants": variants,
                    "preferred": preferred,
                    "samples": samples,
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests;
