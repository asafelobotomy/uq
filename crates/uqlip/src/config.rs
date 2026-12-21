//! `~/.config/uq/uqlip.toml`. Every key is optional; a missing or unreadable file means the
//! defaults. The Settings page and `uqctl clip config` write this file (never the daemon).

use crate::privacy::Privacy;
use crate::store::Limits;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where the shell opens the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Popup {
    /// In the middle of the focused screen.
    #[default]
    Centre,
    /// Under the bar's Clipboard island, like the other islands' popups. In the centre on a
    /// screen whose bar doesn't show that island.
    Island,
}

impl Popup {
    pub fn parse(name: &str) -> Option<Popup> {
        match name {
            "centre" => Some(Popup::Centre),
            "island" => Some(Popup::Island),
            _ => None,
        }
    }
}

/// A name this version doesn't know is the default, not a reason to drop the whole file.
fn lenient_popup<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Popup, D::Error> {
    let v = toml::Value::deserialize(d)?;
    Ok(v.as_str().and_then(Popup::parse).unwrap_or_default())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Keep a history at all. Off, the daemon still runs but stores nothing.
    pub enabled: bool,
    /// Unpinned entries kept.
    pub max_items: usize,
    /// Largest image or text stored, in MiB.
    pub max_entry_mb: u64,
    /// Unpinned entries older than this many hours are forgotten; 0 keeps them until pruned.
    pub expire_hours: u64,
    /// Forget the unpinned entries each time uqlip starts (it starts with the session).
    pub clear_on_login: bool,
    #[serde(deserialize_with = "lenient_popup")]
    pub popup: Popup,
    pub privacy: Privacy,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            max_items: Limits::default().max_items,
            max_entry_mb: 16,
            expire_hours: 0,
            clear_on_login: false,
            popup: Popup::default(),
            privacy: Privacy::default(),
        }
    }
}

impl Config {
    pub fn limits(&self) -> Limits {
        Limits {
            max_items: self.max_items.clamp(1, 5000),
            max_entry_bytes: self.max_entry_mb.clamp(1, 256) * 1024 * 1024,
        }
    }

    pub fn load(path: &Path) -> Config {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn config_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
        .join("uq/uqlip.toml")
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/share"))
        .join("uq/uqlip")
}

pub fn socket_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("uq/uqlip.sock")
}
