//! `org.freedesktop.FileManager1` follows the default app for folders (uQportal or Dolphin,
//! whichever the person picked), at every login. The logic is `uq_core::filemanager1`; the
//! Settings app's Default apps page runs it again when the choice changes.

use uq_core::filemanager1::{Outcome, Where, sync as apply};

/// Bring the user's activation file in line; true when the bus must reload.
pub fn sync(w: &Where) -> bool {
    match apply(w) {
        Ok(o) => {
            match &o {
                Outcome::Wrote(exec) => tracing::info!("file manager service: started as {exec}"),
                Outcome::Removed => tracing::info!("file manager service: the bus picks again"),
                Outcome::Theirs => {
                    tracing::debug!("file manager service: the person's own file is kept")
                }
                Outcome::Unchanged => {}
            }
            o.changed()
        }
        Err(e) => {
            tracing::warn!(
                "[START-004] file manager service: {}: {e}",
                w.user_dir.display()
            );
            false
        }
    }
}
