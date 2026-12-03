//! Dolphin's settings on uQ: the ones that show the most about files, set once. Dolphin's own
//! defaults hide a lot (a short breadcrumb, no tooltips, icons without sizes or dates, folder
//! sizes as item counts). uqd sets these the first time it applies a theme with Dolphin
//! installed, and records that it did, so anything changed in Dolphin's settings afterwards,
//! even back to Dolphin's own default, stays as the user left it. A key already in the file is
//! never touched.
//!
//! - the full path in the location bar and the title bar;
//! - file details in a tooltip on hover, and a full-width status bar with the zoom slider;
//! - archives (zip, tar) open as folders;
//! - folder sizes are the size of everything inside, counted 20 levels deep (Dolphin's most),
//!   not a count of items;
//! - dates are the exact date and time, not "Yesterday" or "5 minutes ago";
//! - "Copy To" and "Move To" in the right-click menu;
//! - the Details view, with Name, Size, Modified and Type columns, and hidden files sorted last.
//!   This goes in Dolphin's global view properties, only while they hold nothing but what Dolphin
//!   writes on its first run (a version and a timestamp).

use crate::atomic::atomic_write;
use crate::dolphin::{read_or_empty, value_of, with_entry};
use crate::paths::Paths;
use std::io;
use std::path::{Path, PathBuf};

/// `(group, key, value)` for `~/.config/dolphinrc`.
pub const DOLPHINRC: &[(&str, &str, &str)] = &[
    ("[General]", "ShowFullPath", "true"),
    ("[General]", "ShowFullPathInTitlebar", "true"),
    ("[General]", "ShowToolTips", "true"),
    ("[General]", "ShowStatusBar", "FullWidth"),
    ("[General]", "ShowZoomSlider", "true"),
    ("[General]", "BrowseThroughArchives", "true"),
    ("[ContentDisplay]", "DirectorySizeMode", "ContentSize"),
    ("[ContentDisplay]", "RecursiveDirectorySizeLimit", "20"),
    ("[ContentDisplay]", "UseShortRelativeDates", "false"),
    ("[ContextMenu]", "ShowCopyMoveMenu", "true"),
];

/// Dolphin's global view properties (`.directory` format; Dolphin moves them into the folder's
/// extended attributes the next time it saves them). `ViewMode=1` is the Details view;
/// `CustomizedDetails` tells Dolphin the column list was chosen, not left empty.
pub const GLOBAL_VIEW: &str = "[Dolphin]\nSortHiddenLast=true\nVersion=4\nViewMode=1\n\
VisibleRoles=Details_text,Details_size,Details_modificationtime,Details_type,CustomizedDetails\n\n\
[Settings]\nHiddenFilesShown=false\n";

/// `dolphinrc` text with every default it doesn't set yet, or `None` when it sets them all.
pub fn with_defaults(existing: &str) -> Option<String> {
    let mut text = existing.to_string();
    for (group, key, value) in DOLPHINRC {
        if value_of(&text, group, key).is_none() {
            text = with_entry(&text, group, key, value);
        }
    }
    (text != existing).then_some(text)
}

/// The folder Dolphin keeps its global view properties in.
pub fn global_view_dir(data_home: &Path) -> PathBuf {
    data_home.join("dolphin/view_properties/global")
}

/// The extended attribute Dolphin keeps a folder's view properties in.
const VIEW_XATTR: &str = "user.kde.fm.viewproperties#1";

/// The value of extended attribute `name` on `path`, empty when it has none.
fn xattr(path: &Path, name: &str) -> String {
    use std::os::unix::ffi::OsStrExt;
    let (Ok(p), Ok(n)) = (
        std::ffi::CString::new(path.as_os_str().as_bytes()),
        std::ffi::CString::new(name),
    ) else {
        return String::new();
    };
    let mut buf = vec![0u8; 64 * 1024];
    // SAFETY: both strings are NUL-terminated and `buf` is writable for its whole length.
    let len = unsafe { libc::getxattr(p.as_ptr(), n.as_ptr(), buf.as_mut_ptr().cast(), buf.len()) };
    if len <= 0 {
        return String::new();
    }
    buf.truncate(len as usize);
    String::from_utf8_lossy(&buf).into_owned()
}

/// Whether view-properties text chooses nothing: no key but `Version` and `Timestamp`.
pub fn chooses_nothing(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('[') && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .all(|(k, _)| matches!(k.trim(), "Version" | "Timestamp"))
}

/// Whether Dolphin's global view properties choose nothing yet, in the `.directory` file and
/// in the folder's extended attribute (where Dolphin 24.12 and later saves them).
fn global_view_untouched(dir: &Path) -> bool {
    let file = std::fs::read_to_string(dir.join(".directory")).unwrap_or_default();
    chooses_nothing(&file) && chooses_nothing(&xattr(dir, VIEW_XATTR))
}

/// Whether Dolphin is installed (on PATH).
pub fn dolphin_installed() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|d| d.join("dolphin").is_file()))
}

/// Set the defaults once. `installed` is whether Dolphin is installed: until it is, nothing is
/// written or recorded. `Ok(true)` when a file changed.
pub fn apply_once(p: &Paths, installed: bool) -> io::Result<bool> {
    let marker = p.state_file.with_file_name("dolphin-defaults");
    if !installed || marker.exists() {
        return Ok(false);
    }
    let s = &p.startup;
    let rc = s.config_home.join("dolphinrc");
    let mut changed = false;
    if let Some(new) = with_defaults(&read_or_empty(&rc)?) {
        atomic_write(&rc, &new)?;
        changed = true;
    }
    let global = global_view_dir(&s.data_home);
    if global_view_untouched(&global) {
        std::fs::create_dir_all(&global)?;
        atomic_write(&global.join(".directory"), GLOBAL_VIEW)?;
        changed = true;
    }
    atomic_write(&marker, "")?;
    Ok(changed)
}

#[cfg(test)]
#[path = "dolphin_defaults_tests.rs"]
mod tests;
