//! Text drawing for every app (Settings › Appearance › Fonts › Text drawing): a fontconfig file
//! under `~/.config/fontconfig/conf.d/`, which Qt, GTK, Xft and the shell all read. The system's
//! own defaults (smooth, slight, greys) need no file, so uQ removes its file then.

use crate::atomic::atomic_write;
use crate::paths::Paths;
use crate::settings::FontRendering;
use std::path::PathBuf;

/// The first line of uQ's file: only a file that starts with it is ever replaced or removed.
pub const MARKER: &str =
    "<!-- uQ text drawing: Settings › Appearance › Fonts. uQ rewrites this file. -->";

pub fn path(p: &Paths) -> PathBuf {
    p.startup
        .config_home
        .join("fontconfig/conf.d/60-uq-text-drawing.conf")
}

/// The file for `r`, or `None` when `r` is the system's own default.
pub fn render(r: FontRendering) -> Option<String> {
    if r == FontRendering::SYSTEM {
        return None;
    }
    let edit = |name: &str, value: String| {
        format!("    <edit name=\"{name}\" mode=\"assign\">{value}</edit>\n")
    };
    let mut edits = edit("antialias", format!("<bool>{}</bool>", r.antialias));
    let hinting = r.hinting != crate::settings::Hinting::None;
    edits += &edit("hinting", format!("<bool>{hinting}</bool>"));
    edits += &edit("hintstyle", format!("<const>{}</const>", r.hinting.fc()));
    edits += &edit("rgba", format!("<const>{}</const>", r.subpixel.name()));
    let filter = if r.subpixel == crate::settings::Subpixel::None {
        "lcdnone"
    } else {
        "lcddefault"
    };
    edits += &edit("lcdfilter", format!("<const>{filter}</const>"));
    Some(format!(
        "{MARKER}\n<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n\
         <fontconfig>\n  <match target=\"font\">\n{edits}  </match>\n</fontconfig>\n"
    ))
}

/// Write (or remove) uQ's file for `r`. A file of the same name that uQ didn't write is left
/// alone. `Ok(true)` when something changed.
pub fn sync(p: &Paths, r: FontRendering) -> std::io::Result<bool> {
    let path = path(p);
    let existing = match std::fs::read_to_string(&path) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if existing.as_deref().is_some_and(|s| !s.starts_with(MARKER)) {
        return Ok(false);
    }
    match (render(r), existing) {
        (Some(new), Some(old)) if new == old => Ok(false),
        (Some(new), _) => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            atomic_write(&path, &new).map(|()| true)
        }
        (None, Some(_)) => std::fs::remove_file(&path).map(|()| true),
        (None, None) => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Hinting, Subpixel};

    fn paths(home: &std::path::Path) -> Paths {
        Paths::under(home)
    }

    #[test]
    fn the_system_default_needs_no_file() {
        assert_eq!(render(FontRendering::SYSTEM), None);
    }

    #[test]
    fn a_choice_names_every_key() {
        let r = FontRendering {
            antialias: true,
            hinting: Hinting::Full,
            subpixel: Subpixel::Rgb,
        };
        let text = render(r).unwrap();
        assert!(text.starts_with(MARKER));
        for want in [
            "<edit name=\"antialias\" mode=\"assign\"><bool>true</bool></edit>",
            "<edit name=\"hinting\" mode=\"assign\"><bool>true</bool></edit>",
            "<const>hintfull</const>",
            "<edit name=\"rgba\" mode=\"assign\"><const>rgb</const></edit>",
            "<const>lcddefault</const>",
        ] {
            assert!(text.contains(want), "{want}\n{text}");
        }
        let off = render(FontRendering {
            antialias: false,
            hinting: Hinting::None,
            subpixel: Subpixel::None,
        })
        .unwrap();
        assert!(off.contains("<bool>false</bool></edit>\n    <edit name=\"hinting\" mode=\"assign\"><bool>false</bool>"));
        assert!(off.contains("<const>lcdnone</const>"));
    }

    #[test]
    fn sync_writes_replaces_and_removes_only_its_own_file() {
        let d = tempfile::tempdir().unwrap();
        let p = paths(d.path());
        let sharp = FontRendering {
            hinting: Hinting::Full,
            ..FontRendering::SYSTEM
        };
        assert!(sync(&p, sharp).unwrap());
        assert!(!sync(&p, sharp).unwrap());
        assert!(path(&p).is_file());
        assert!(sync(&p, FontRendering::SYSTEM).unwrap());
        assert!(!path(&p).exists());
        assert!(!sync(&p, FontRendering::SYSTEM).unwrap());
        std::fs::write(path(&p), "<fontconfig>mine</fontconfig>").unwrap();
        assert!(!sync(&p, sharp).unwrap());
        assert!(!sync(&p, FontRendering::SYSTEM).unwrap());
        assert_eq!(
            std::fs::read_to_string(path(&p)).unwrap(),
            "<fontconfig>mine</fontconfig>"
        );
    }
}
