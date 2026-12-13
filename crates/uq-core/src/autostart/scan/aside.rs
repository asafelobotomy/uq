//! Files of the user's own autostart folder that uQ turns off by setting them aside.
//!
//! An app's own "start at login" switch (emobie, uQbit, appOFholding, oysterAV and the
//! Background portal) writes or removes its file in the user's autostart folder and reads the
//! file's presence back. So that the Startup page and those switches always agree, and the
//! newest change wins, the Startup page turns such a file off by moving it to
//! [`StartupPaths::autostart_off`](crate::paths::StartupPaths::autostart_off) and on by moving
//! it back, instead of keeping an `enabled` choice that overrides the file. A file the app
//! writes again later is simply on; the copy uQ kept goes.
//!
//! This applies only to a file with no system entry of the same id: a system entry is turned
//! off with a hidden copy (R15), and a file of the user's own that shadows one keeps its choice.

use super::{Found, is_marked, read_folder};
use crate::autostart::Autostart;
use std::path::{Path, PathBuf};

/// One move the Startup page's switch asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    /// Turn off: the user's file goes to the set-aside folder.
    Aside { id: String, from: PathBuf },
    /// Turn on: the set-aside file goes back to the user's folder.
    Back { id: String, from: PathBuf },
}

/// What [`plan`] asks for: the moves, the stale set-aside copies to delete, and the ids whose
/// `enabled` choice is carried by the files and is cleared from the state once moved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub moves: Vec<Move>,
    pub stale: Vec<PathBuf>,
    pub settled: Vec<String>,
}

/// Merge the set-aside folder's files into `found` (kept sorted by id).
pub fn add_aside(found: &mut Vec<Found>, dir: &Path) {
    for (id, path, text) in read_folder(dir) {
        match found.binary_search_by(|f| f.id.as_str().cmp(&id)) {
            Ok(i) => found[i].aside = Some((path, text)),
            Err(i) => found.insert(
                i,
                Found {
                    id,
                    user: None,
                    system: None,
                    aside: Some((path, text)),
                },
            ),
        }
    }
}

/// The user's own (unmarked) file, when the entry has no system file.
fn own_only(f: &Found) -> Option<&PathBuf> {
    if f.system.is_some() {
        return None;
    }
    f.user
        .as_ref()
        .filter(|(_, t)| !is_marked(t))
        .map(|(p, _)| p)
}

/// The moves that carry out the state's `enabled` choices for files of the user's own, and the
/// set-aside copies that a newer file (or a system entry) has replaced.
pub fn plan(found: &[Found], state: &Autostart) -> Plan {
    let mut out = Plan::default();
    for f in found {
        let wanted = state.choice(&f.id).and_then(|c| c.enabled);
        let own = own_only(f);
        let aside_only = f.user.is_none() && f.system.is_none();
        let aside = f.aside.as_ref().map(|(p, _)| p);
        match (own, aside, wanted) {
            (Some(from), _, Some(false)) => out.moves.push(Move::Aside {
                id: f.id.clone(),
                from: from.clone(),
            }),
            (None, Some(from), Some(true)) if aside_only => out.moves.push(Move::Back {
                id: f.id.clone(),
                from: from.clone(),
            }),
            // The app (or the person) wrote the file again: it is on, and uQ's copy is old.
            (_, Some(stale), _) if !aside_only => out.stale.push(stale.clone()),
            _ => {}
        }
        if wanted.is_some() && (own.is_some() || aside_only) {
            out.settled.push(f.id.clone());
        }
    }
    out
}

/// Clear the `enabled` choice of each settled id whose move didn't fail, and drop the choices
/// left empty. Returns whether anything changed.
pub fn settle(state: &mut Autostart, settled: &[String], failed: &[String]) -> bool {
    let mut changed = false;
    for c in &mut state.files {
        if c.enabled.is_some() && settled.contains(&c.id) && !failed.contains(&c.id) {
            c.enabled = None;
            changed = true;
        }
    }
    state.prune_empty_choices();
    changed
}
