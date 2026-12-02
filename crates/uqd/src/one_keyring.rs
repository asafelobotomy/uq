//! One keyring (uQ 0.3.55): once per person, KDE apps are pointed at GNOME Keyring, the keyring
//! uQ's login screen unlocks, so KDE Wallet stops being a second password store
//! (`uq_core::kwalletrc` has the keys and why). Done before the startup apps, so a KDE app
//! started at login already reads them. Remembered in a file beside `state.toml`: a person who
//! turns KDE Wallet's own store back on later keeps it.

use std::path::{Path, PathBuf};

/// The file that remembers it was done, beside `state.toml`.
pub const DONE_FILE: &str = "one-keyring-done";
/// GNOME Keyring's daemon: without it there is no Secret Service to point KDE apps at.
pub const DAEMON: &str = "/usr/bin/gnome-keyring-daemon";

pub struct Where {
    pub kwalletrc: PathBuf,
    pub done: PathBuf,
    pub daemon: PathBuf,
}

impl Where {
    pub fn new(config_home: &Path, state_dir: &Path) -> Where {
        Where {
            kwalletrc: config_home.join("kwalletrc"),
            done: state_dir.join(DONE_FILE),
            daemon: PathBuf::from(DAEMON),
        }
    }
}

/// Write the keys if this person hasn't had them yet. Returns whether `kwalletrc` changed.
pub fn run(w: &Where) -> bool {
    if w.done.exists() || !w.daemon.exists() {
        return false;
    }
    // A file too odd to read (not UTF-8, a folder) is left alone, and so is the step.
    let existing = match std::fs::read_to_string(&w.kwalletrc) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return false,
    };
    let mut changed = false;
    if let Some(text) = uq_core::kwalletrc::with_keyring(&existing) {
        let target = std::fs::canonicalize(&w.kwalletrc).unwrap_or_else(|_| w.kwalletrc.clone());
        if let Some(dir) = target.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = uq_core::atomic::atomic_write(&target, &text) {
            tracing::warn!("[START-004] one keyring: writing {}: {e}", target.display());
            return false;
        }
        changed = true;
    }
    if let Some(dir) = w.done.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = uq_core::atomic::atomic_write(&w.done, "1\n") {
        tracing::warn!("[START-004] one keyring: writing {}: {e}", w.done.display());
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(d: &Path) -> Where {
        let daemon = d.join("gnome-keyring-daemon");
        std::fs::write(&daemon, "").unwrap();
        Where {
            kwalletrc: d.join("config/kwalletrc"),
            done: d.join("state").join(DONE_FILE),
            daemon,
        }
    }

    #[test]
    fn once_per_person() {
        let d = tempfile::tempdir().unwrap();
        let w = at(d.path());
        assert!(run(&w));
        let text = std::fs::read_to_string(&w.kwalletrc).unwrap();
        assert!(text.contains("[KSecretD]\nEnabled=false"), "{text}");
        assert!(text.contains("MigrateTo3rdParty=true"), "{text}");
        // They turn KDE Wallet's own store back on: the next login leaves it.
        std::fs::write(&w.kwalletrc, "[Migration]\nMigrateTo3rdParty=false\n").unwrap();
        assert!(!run(&w));
        assert_eq!(
            std::fs::read_to_string(&w.kwalletrc).unwrap(),
            "[Migration]\nMigrateTo3rdParty=false\n"
        );
    }

    #[test]
    fn waits_for_gnome_keyring_and_keeps_a_chosen_backend() {
        let d = tempfile::tempdir().unwrap();
        let mut w = at(d.path());
        w.daemon = d.path().join("missing");
        assert!(!run(&w));
        assert!(
            !w.done.exists(),
            "tried again once GNOME Keyring is installed"
        );
        let w = at(d.path());
        std::fs::create_dir_all(w.kwalletrc.parent().unwrap()).unwrap();
        std::fs::write(&w.kwalletrc, "[KSecretD]\nEnabled=true\n").unwrap();
        assert!(!run(&w));
        assert!(w.done.exists());
    }
}
