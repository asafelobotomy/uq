//! Electron apps: telling one apart from other programs, so a per-app "Run on" reaches it.
//!
//! Electron 38 removed `ELECTRON_OZONE_PLATFORM_HINT` and runs on Wayland by default; the only
//! way left to pick a platform is the `--ozone-platform=` flag on its command line (the same
//! spelling as the browsers', see [`super::browsers::PLATFORM_FLAG`]). uQ still sets the
//! variable too, for apps on an older Electron.
//!
//! An app is taken as Electron when its program, after links, is:
//! - a script that names Electron or an `app.asar` (Arch's system-Electron apps, such as
//!   `exec electron37 /usr/lib/foo/app.asar`), or
//! - a binary whose folder has Electron's app bundle: `resources/app.asar`,
//!   `resources/app` or `resources/default_app.asar` (Discord, Slack, VS Code, Obsidian, the
//!   Electron binary itself).
//!
//! Flatpak apps are not looked into (`flatpak run` hides the program).

use std::io::Read;
use std::path::{Path, PathBuf};

/// How much of a script is read when looking for Electron.
const SCRIPT_BYTES: u64 = 16 * 1024;

/// Whether `program` (a name looked up on `PATH`, or a path) is an Electron app.
pub fn is_electron(program: &str) -> bool {
    resolve(program).is_some_and(|p| is_electron_path(&p))
}

/// `program` as a file: a path as given, a bare name looked up on `PATH`.
fn resolve(program: &str) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    if program.contains('/') {
        return Some(PathBuf::from(program));
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(program))
        .find(|p| p.is_file())
}

/// Whether the file at `path` (links followed) is an Electron app.
pub fn is_electron_path(path: &Path) -> bool {
    let Ok(real) = path.canonicalize() else {
        return false;
    };
    let Ok(mut f) = std::fs::File::open(&real) else {
        return false;
    };
    let mut head = Vec::new();
    if f.by_ref()
        .take(SCRIPT_BYTES)
        .read_to_end(&mut head)
        .is_err()
    {
        return false;
    }
    if head.starts_with(b"#!") {
        let text = String::from_utf8_lossy(&head);
        return text.contains("electron") || text.contains("app.asar");
    }
    let Some(dir) = real.parent() else {
        return false;
    };
    let res = dir.join("resources");
    res.join("app.asar").is_file()
        || res.join("app").is_dir()
        || res.join("default_app.asar").is_file()
}
