//! The problems a person doesn't want on the page any more (they know, or it can't be helped),
//! in `~/.local/state/uq/problems-hidden.json`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The most kept: a service's entry is for one time it stopped, so old ones pile up.
const MOST: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hidden {
    #[serde(default)]
    keys: BTreeSet<String>,
}

impl Hidden {
    fn path(state_dir: &Path) -> PathBuf {
        state_dir.join("problems-hidden.json")
    }

    /// Nothing is hidden when there is no file or it can't be read.
    pub fn load(state_dir: &Path) -> Hidden {
        std::fs::read_to_string(Self::path(state_dir))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn has(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    /// Hide `key`, or show it again.
    pub fn set(state_dir: &Path, key: &str, on: bool) -> Result<(), String> {
        let mut h = Self::load(state_dir);
        if on {
            if h.keys.len() >= MOST && !h.has(key) {
                return Err("too many problems are hidden: show some again first".into());
            }
            h.keys.insert(key.to_string());
        } else {
            h.keys.remove(key);
        }
        std::fs::create_dir_all(state_dir)
            .and_then(|()| serde_json::to_string_pretty(&h).map_err(std::io::Error::other))
            .and_then(|t| uq_core::atomic::atomic_write(&Self::path(state_dir), &t))
            .map_err(|e| format!("couldn't save that: {e}"))
    }
}
