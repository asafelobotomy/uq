//! More quick links in Dolphin's Places panel on uQ, added once, the first time uqd sees the
//! places file Dolphin makes on its first run. A marker in uQ's state folder records it, so a
//! place the user removes isn't put back, and a place already in the file (hidden or not) is
//! left as it is.
//!
//! - Videos (the folder `user-dirs.dirs` names), after Pictures, when the folder exists;
//! - Projects (`~/Projects`), after Documents, when the folder exists;
//! - Root (`/`), after Trash: the whole system, with "Open as Administrator" on what you can't
//!   change;
//! - Recent Files and Recent Locations (kio-extras' `recentlyused:/`), in the Recent group.

use crate::atomic::atomic_write;
use crate::dolphin::{file_url, user_dir};
use crate::paths::Paths;
use std::io;

/// One quick link: its URL, title, icon, and the places it goes after (the first one found).
pub struct Place {
    pub href: String,
    pub title: &'static str,
    pub icon: &'static str,
    pub after: Vec<String>,
}

/// `user-places.xbel` text with a place for `href`, right after the first bookmark in `after`
/// that the file has (else before the first non-file place, else at the end), or `None` when
/// the file already has one for `href` or isn't a places file.
pub fn with_place(
    existing: &str,
    href: &str,
    title: &str,
    icon: &str,
    after: &[String],
) -> Option<String> {
    if existing.contains(&format!("href=\"{href}\"")) || !existing.contains("</xbel>") {
        return None;
    }
    let place = format!(
        " <bookmark href=\"{href}\">\n  <title>{title}</title>\n  <info>\n   <metadata owner=\"http://freedesktop.org\">\n    <bookmark:icon name=\"{icon}\"/>\n   </metadata>\n  </info>\n </bookmark>\n"
    );
    let after_one = after.iter().find_map(|a| {
        let i = existing.find(&format!("<bookmark href=\"{a}\">"))?;
        existing[i..]
            .find("</bookmark>\n")
            .map(|j| i + j + "</bookmark>\n".len())
    });
    let at = after_one
        .or_else(|| {
            existing
                .match_indices(" <bookmark href=\"")
                .find(|(i, _)| !existing[i + 17..].starts_with("file://"))
                .map(|(i, _)| i)
        })
        .unwrap_or_else(|| existing.rfind("</xbel>").expect("checked above"));
    Some(format!("{}{place}{}", &existing[..at], &existing[at..]))
}

/// The quick links for this user, in the order they are added. Folders that don't exist are
/// left out.
pub fn places(p: &Paths) -> Vec<Place> {
    let s = &p.startup;
    let dir = |key, fallback| user_dir(&s.config_home, &s.home, key, fallback);
    let pictures = dir("PICTURES", "Pictures");
    let videos = dir("VIDEOS", "Videos");
    let projects = s.home.join("Projects");
    let mut out = Vec::new();
    if videos.is_dir() {
        out.push(Place {
            href: file_url(&videos),
            title: "Videos",
            icon: "folder-videos",
            after: vec![file_url(&pictures.join("Screenshots")), file_url(&pictures)],
        });
    }
    if projects.is_dir() {
        out.push(Place {
            href: file_url(&projects),
            title: "Projects",
            icon: "folder-development",
            after: vec![file_url(&dir("DOCUMENTS", "Documents")), file_url(&s.home)],
        });
    }
    out.push(Place {
        href: "file:///".into(),
        title: "Root",
        icon: "folder-root",
        after: vec!["trash:/".into()],
    });
    out.push(Place {
        href: "recentlyused:/files".into(),
        title: "Recent Files",
        icon: "document-open-recent",
        after: vec!["trash:/".into()],
    });
    out.push(Place {
        href: "recentlyused:/locations".into(),
        title: "Recent Locations",
        icon: "folder-open-recent",
        after: vec!["recentlyused:/files".into()],
    });
    out
}

/// Add every quick link once, when Dolphin has made its places file. `Ok(true)` when it changed.
pub fn add_once(p: &Paths) -> io::Result<bool> {
    let marker = p.state_file.with_file_name("dolphin-places");
    let file = p.startup.data_home.join("user-places.xbel");
    if marker.exists() || !file.is_file() {
        return Ok(false);
    }
    let existing = std::fs::read_to_string(&file)?;
    let mut text = existing.clone();
    for place in places(p) {
        if let Some(new) = with_place(&text, &place.href, place.title, place.icon, &place.after) {
            text = new;
        }
    }
    if text != existing {
        atomic_write(&file, &text)?;
    }
    atomic_write(&marker, "")?;
    Ok(text != existing)
}

#[cfg(test)]
#[path = "dolphin_places_tests.rs"]
mod tests;
