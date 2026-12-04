//! The settings uQ keeps outside `state.toml`: the controller's (`uqpad.toml`) and the
//! clipboard's (`uqlip.toml`), both in `~/.config/uq`. A restore point and a settings backup
//! carry a copy of each, and "Reset all settings" removes them, so every way back covers them.

use super::RestoreStore;
use crate::atomic::atomic_write;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Each file in `~/.config/uq`, and the socket (in `$XDG_RUNTIME_DIR/uq`) of the service that
/// reads it again when told to.
pub const FILES: [(&str, &str); 2] = [("uqpad.toml", "uqpad.sock"), ("uqlip.toml", "uqlip.sock")];

/// The largest file carried (a real one is well under 1 KiB).
pub const MAX_BYTES: usize = 64 * 1024;

/// File name to text. A file that isn't there has no entry: its settings are the defaults.
pub type Companions = BTreeMap<String, String>;

/// `~/.config/uq`, from `$XDG_CONFIG_HOME`.
pub fn dir(config_home: &Path) -> PathBuf {
    config_home.join("uq")
}

/// The files as they are now. An unreadable or oversized one is left out.
pub fn read(dir: &Path) -> Companions {
    FILES
        .iter()
        .filter_map(|(name, _)| {
            let text = std::fs::read_to_string(dir.join(name)).ok()?;
            (text.len() <= MAX_BYTES).then(|| (name.to_string(), text))
        })
        .collect()
}

/// Make the files what `want` holds: each named one is written, each other one removed (its
/// service then uses the defaults). Names that aren't in [`FILES`] are ignored.
pub fn write(dir: &Path, want: &Companions) -> io::Result<()> {
    for (name, _) in FILES {
        let path = dir.join(name);
        match want.get(name).filter(|t| t.len() <= MAX_BYTES) {
            Some(text) => {
                std::fs::create_dir_all(dir)?;
                atomic_write(&path, text)?;
            }
            None => match std::fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            },
        }
    }
    Ok(())
}

/// Tell each running service to read its file again. One that isn't running reads it when it
/// starts, so a failure here is nothing to report.
pub fn reload(runtime_dir: &Path) {
    for (_, socket) in FILES {
        let Ok(mut s) = UnixStream::connect(runtime_dir.join("uq").join(socket)) else {
            continue;
        };
        let t = Some(Duration::from_millis(500));
        let _ = (s.set_read_timeout(t), s.set_write_timeout(t));
        let _ = s.write_all(b"{\"cmd\":\"reload\"}\n");
        let _ = io::Read::read(&mut s, &mut [0u8; 256]);
    }
}

/// The table of a settings backup that holds the files.
const BACKUP_TABLE: &str = "settings_files";

/// A settings backup's text with the files added, as its last table.
pub fn add_to_backup(backup: &str, files: &Companions) -> String {
    let mut table = toml::Table::new();
    let inner = files
        .iter()
        .map(|(k, v)| (k.clone(), toml::Value::String(v.clone())))
        .collect();
    table.insert(BACKUP_TABLE.into(), toml::Value::Table(inner));
    let tail = toml::to_string(&table).expect("a table of strings serialises");
    format!("{}\n\n{tail}", backup.trim_end())
}

/// The files a settings backup holds. `None` for a backup saved before uQ kept them (they are
/// then left as they are).
pub fn from_backup(backup: &str) -> Option<Companions> {
    let table: toml::Table = toml::from_str(backup).ok()?;
    let files = table.get(BACKUP_TABLE)?.as_table()?;
    Some(
        files
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect(),
    )
}

impl RestoreStore {
    /// Also keep a copy of the files in `dir` (`~/.config/uq`) with every point saved.
    pub fn with_companions(mut self, dir: impl Into<PathBuf>) -> RestoreStore {
        self.companions = Some(dir.into());
        self
    }

    pub(super) fn companions_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.files.json"))
    }

    pub(super) fn save_companions(&self, id: &str) {
        let Some(dir) = &self.companions else { return };
        let text = serde_json::to_string(&read(dir)).expect("a string map serialises");
        if let Err(e) = atomic_write(&self.companions_path(id), &text) {
            tracing::warn!("[STATE-005] restore point {id}: saving uqpad and uqlip settings: {e}");
        }
    }

    /// The copy point `id` holds. `None` for a point saved before uQ kept one (the files are
    /// then left as they are), or one whose copy can't be read.
    pub fn load_companions(&self, id: &str) -> Option<Companions> {
        let path = self.companions_path(Self::checked(id).ok()?);
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::PointKind;
    use crate::state::State;

    #[test]
    fn write_makes_the_folder_match_and_ignores_other_names() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("uq");
        let mut want = Companions::new();
        want.insert("uqpad.toml".into(), "enabled = false\n".into());
        want.insert("../evil".into(), "x".into());
        write(&dir, &want).unwrap();
        assert_eq!(read(&dir), {
            let mut m = want.clone();
            m.remove("../evil");
            m
        });
        assert!(!d.path().join("evil").exists());
        std::fs::write(dir.join("uqlip.toml"), "enabled = false\n").unwrap();
        write(&dir, &Companions::new()).unwrap();
        assert!(read(&dir).is_empty());
        // Nothing there, nothing to remove: still fine.
        write(&d.path().join("missing"), &Companions::new()).unwrap();
    }

    #[test]
    fn a_backup_holds_the_files_and_an_older_one_says_it_has_none() {
        let body = State::default().to_toml().unwrap();
        assert!(from_backup(&body).is_none());
        // No file at all is still an answer: the defaults.
        let empty = add_to_backup(&body, &Companions::new());
        assert_eq!(from_backup(&empty), Some(Companions::new()));
        let mut files = Companions::new();
        files.insert(
            "uqlip.toml".into(),
            "max_items = 7\n[privacy]\nx = \"\"\"q\"\"\"\n".into(),
        );
        let text = add_to_backup(&body, &files);
        assert_eq!(from_backup(&text), Some(files));
        // The settings still read as they did.
        assert_eq!(
            State::parse_strict(&text).unwrap(),
            State::parse_strict(&body).unwrap()
        );
    }

    #[test]
    fn a_point_carries_the_files_and_deleting_it_removes_them() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("uq");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("uqlip.toml"), "max_items = 7\n").unwrap();
        let s = RestoreStore::open(d.path().join("restore")).with_companions(&dir);
        let p = s
            .save(&State::default(), "p", PointKind::Manual, 1_700_000_000)
            .unwrap();
        std::fs::remove_file(dir.join("uqlip.toml")).unwrap();
        let got = s.load_companions(&p.id).unwrap();
        assert_eq!(
            got.get("uqlip.toml").map(String::as_str),
            Some("max_items = 7\n")
        );
        assert!(!got.contains_key("uqpad.toml"));
        s.delete(&p.id).unwrap();
        assert!(s.load_companions(&p.id).is_none());
        assert!(!s.companions_path(&p.id).exists());
        // A store that keeps no copy (an older point) says so.
        let plain = RestoreStore::open(d.path().join("plain"));
        let p = plain
            .save(&State::default(), "p", PointKind::Manual, 1_700_000_000)
            .unwrap();
        assert!(plain.load_companions(&p.id).is_none());
    }
}
