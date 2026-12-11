//! Who answers `org.freedesktop.FileManager1` ("Show in folder" from browsers, download
//! managers, Qt and GTK apps): the person's default app for folders.
//!
//! uQportal and Dolphin each install a D-Bus activation file for that name in
//! `/usr/share/dbus-1/services/`. The bus keeps the first file it reads and ignores the rest
//! (dbus-broker reads each folder in name order), so which one starts has nothing to do with
//! the person's choice: with Dolphin as the default, uQportal still opened. A file of the same
//! name in the user's own `~/.local/share/dbus-1/services/` is read before every system one, so
//! uQ writes one there that copies the activation file of the default app for folders, and
//! takes it away when no installed file manager matches. With no default set, Dolphin answers
//! when installed, as for uQ's own "Show in folder". A file there that uQ didn't write is
//! the person's own choice and is never touched.

use std::path::{Path, PathBuf};

use crate::desktop_entry::{find_in_dirs, parse_exec, read_entry};
use crate::mimeapps;

pub const BUS_NAME: &str = "org.freedesktop.FileManager1";
/// The user file uQ writes, named after the bus name as the D-Bus spec asks.
pub const FILE_NAME: &str = "org.freedesktop.FileManager1.service";
/// The first line of a file uQ wrote.
pub const MARK: &str =
    "# Written by uQ: org.freedesktop.FileManager1 follows the default app for folders.";
/// The largest service file read.
const MAX_FILE: u64 = 64 * 1024;

/// Where to look.
pub struct Where {
    /// `$XDG_DATA_HOME/dbus-1/services`.
    pub user_dir: PathBuf,
    /// `<each of $XDG_DATA_DIRS>/dbus-1/services`, in order.
    pub system_dirs: Vec<PathBuf>,
    /// Where desktop files are looked up, in order.
    pub app_dirs: Vec<PathBuf>,
    /// The person's `mimeapps.list`, then the system's.
    pub user_list: PathBuf,
    pub system_lists: Vec<PathBuf>,
}

impl Where {
    pub fn new(startup: &crate::paths::StartupPaths) -> Where {
        let services = |d: &Path| d.join("dbus-1/services");
        Where {
            user_dir: services(&startup.data_home),
            system_dirs: startup.data_dirs.iter().map(|d| services(d)).collect(),
            app_dirs: startup.app_dirs(),
            user_list: startup.config_home.join("mimeapps.list"),
            system_lists: mimeapps::system_files(),
        }
    }
}

/// What [`sync`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The user file now starts this program.
    Wrote(String),
    /// uQ's user file was taken away: the bus decides again.
    Removed,
    /// Nothing to change.
    Unchanged,
    /// The person has their own file for the name: left alone.
    Theirs,
}

impl Outcome {
    /// The bus must reload its service files to see the change.
    pub fn changed(&self) -> bool {
        matches!(self, Outcome::Wrote(_) | Outcome::Removed)
    }
}

/// The text of a file when it is a small regular file.
fn read_small(path: &Path) -> Option<String> {
    let m = std::fs::metadata(path).ok()?;
    if !m.is_file() || m.len() > MAX_FILE {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// `(Name, Exec, SystemdService)` of a D-Bus service file.
pub fn parse_service(text: &str) -> Option<(String, String, Option<String>)> {
    let mut inside = false;
    let (mut name, mut exec, mut unit) = (None, None, None);
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == "[D-BUS Service]";
            continue;
        }
        if !inside || t.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let v = v.trim().to_string();
            match k.trim() {
                "Name" => name = Some(v),
                "Exec" => exec = Some(v),
                "SystemdService" => unit = Some(v),
                _ => {}
            }
        }
    }
    Some((name?, exec?, unit))
}

/// What identifies the program a command line starts: the program's file name, or for
/// `flatpak run … APP` the app id.
pub fn program_key(exec: &str) -> Option<String> {
    let argv = parse_exec(exec).ok()?;
    let mut it = argv
        .iter()
        .filter(|a| a.as_str() != "env" && !a.contains('='));
    let prog = Path::new(it.next()?).file_name()?.to_str()?.to_string();
    if prog != "flatpak" {
        return Some(prog);
    }
    let app = it
        .skip_while(|a| *a != "run")
        .skip(1)
        .find(|a| !a.starts_with('-'))?;
    Some(format!("flatpak:{app}"))
}

/// The installed activation files for [`BUS_NAME`], in the order the bus reads them:
/// `(file, Exec, SystemdService)`.
pub fn providers(system_dirs: &[PathBuf]) -> Vec<(PathBuf, String, Option<String>)> {
    let mut out = Vec::new();
    for dir in system_dirs {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "service"))
            .collect();
        files.sort();
        for f in files {
            if let Some((name, exec, unit)) = read_small(&f).as_deref().and_then(parse_service)
                && name == BUS_NAME
            {
                out.push((f, exec, unit));
            }
        }
    }
    out
}

/// The text of the user file for the default app's key, from the matching provider; None when
/// no installed file manager matches it.
pub fn plan(default_key: &str, providers: &[(PathBuf, String, Option<String>)]) -> Option<String> {
    let (_, exec, unit) = providers
        .iter()
        .find(|(_, exec, _)| program_key(exec).as_deref() == Some(default_key))?;
    let mut text = format!("{MARK}\n[D-BUS Service]\nName={BUS_NAME}\nExec={exec}\n");
    if let Some(u) = unit {
        text.push_str(&format!("SystemdService={u}\n"));
    }
    Some(text)
}

/// With no default for folders, uQ opens them in Dolphin (as `uqctl`'s "Show in folder" does),
/// so Dolphin answers when it is installed.
pub const UNSET: &str = "dolphin";

/// The program key of the default app for folders, when one is set and installed; [`UNSET`] when
/// none is set.
pub fn default_key(w: &Where) -> Option<String> {
    let Some(id) = mimeapps::lookup(&w.user_list, &w.system_lists, "inode/directory") else {
        return Some(UNSET.into());
    };
    let (_, exec) = find_in_dirs(&w.app_dirs, &id, |p| read_entry(&read_small(p)?).exec)?;
    program_key(&exec)
}

/// Is any file in the user's folder (other than uQ's own) the person's own for the name?
fn persons_own(user_dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(user_dir) else {
        return false;
    };
    rd.flatten().map(|e| e.path()).any(|p| {
        let Some(text) = read_small(&p) else {
            return false;
        };
        !text.starts_with(MARK) && parse_service(&text).is_some_and(|(n, _, _)| n == BUS_NAME)
    })
}

/// Make the user file match the default app for folders.
pub fn sync(w: &Where) -> std::io::Result<Outcome> {
    if persons_own(&w.user_dir) {
        return Ok(Outcome::Theirs);
    }
    let file = w.user_dir.join(FILE_NAME);
    let current = read_small(&file);
    let want = default_key(w).and_then(|k| plan(&k, &providers(&w.system_dirs)));
    match want {
        Some(text) if current.as_deref() == Some(text.as_str()) => Ok(Outcome::Unchanged),
        Some(text) => {
            std::fs::create_dir_all(&w.user_dir)?;
            crate::atomic::atomic_write(&file, &text)?;
            let exec = parse_service(&text).map(|(_, e, _)| e).unwrap_or_default();
            Ok(Outcome::Wrote(exec))
        }
        None if current.is_some_and(|t| t.starts_with(MARK)) => {
            std::fs::remove_file(&file)?;
            Ok(Outcome::Removed)
        }
        None => Ok(Outcome::Unchanged),
    }
}

/// Ask the session bus to read its service files again, so a change counts now. dbus-broker only
/// watches a folder that existed when it started.
pub async fn reload(conn: &zbus::Connection) {
    let call = conn.call_method(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        Some("org.freedesktop.DBus"),
        "ReloadConfig",
        &(),
    );
    if let Err(e) = call.await {
        tracing::debug!("file manager service: bus reload: {e}");
    }
}

#[cfg(test)]
#[path = "filemanager1_tests.rs"]
mod tests;
