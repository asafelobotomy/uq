//! Startup-page switches for files of the user's own autostart folder: off moves the file to
//! uQ's set-aside folder, on moves it back, so an app's own "start at login" switch (which looks
//! at the file) agrees with the page, and whichever was changed last wins
//! (`uq_core::autostart::scan::aside`).

use super::{present, safe_join};
use std::fs;
use std::io;
use std::path::Path;
use uq_core::autostart::Autostart;
use uq_core::autostart::scan::aside::{self, Move};
use uq_core::autostart::scan::{Found, read_folders};
use uq_core::paths::StartupPaths;

/// The autostart folders and uQ's set-aside folder, merged by id.
pub(crate) fn found_with_aside(paths: &StartupPaths) -> Vec<Found> {
    let mut found = read_folders(&paths.user_autostart(), &paths.system_autostart());
    aside::add_aside(&mut found, &paths.autostart_off());
    found
}

/// Move `from` to `to`, never over something already at `to` unless `replace`. A move across
/// file systems copies and then removes.
fn move_file(from: &Path, to: &Path, replace: bool) -> io::Result<()> {
    if !replace && present(to) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a file of that name is already there",
        ));
    }
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    match fs::rename(from, to) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {
            fs::copy(from, to)?;
            fs::remove_file(from)
        }
        r => r,
    }
}

/// Carry out the state's `enabled` choices for files of the user's own by moving them, delete
/// set-aside copies a newer file replaced, and clear the choices the files now carry. Returns
/// whether `state` changed and a plain message for the first failure. A choice whose move
/// failed stays in the state, so the page and the login run still follow it.
pub(crate) fn apply_own_switches(
    paths: &StartupPaths,
    state: &mut Autostart,
) -> (bool, Option<String>) {
    let plan = aside::plan(&found_with_aside(paths), state);
    let (user, off) = (paths.user_autostart(), paths.autostart_off());
    let mut failed = Vec::new();
    let mut message = None;
    for m in &plan.moves {
        let (id, from, to_dir, replace, what) = match m {
            Move::Aside { id, from } => (id, from, &off, true, "turn off"),
            Move::Back { id, from } => (id, from, &user, false, "turn on"),
        };
        let Some(to) = safe_join(to_dir, id) else {
            failed.push(id.clone());
            continue;
        };
        if let Err(e) = move_file(from, &to, replace) {
            failed.push(id.clone());
            message.get_or_insert(format!("uQ couldn't {what} {id} at login: {e}"));
        }
    }
    for path in &plan.stale {
        if path.parent() == Some(off.as_path()) {
            let _ = fs::remove_file(path);
        }
    }
    let changed = aside::settle(state, &plan.settled, &failed);
    (changed, message)
}
