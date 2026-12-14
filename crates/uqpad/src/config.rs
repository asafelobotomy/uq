//! `~/.config/uq/uqpad.toml`. Every key is optional; a missing or unreadable file means the
//! defaults. The Settings page and `uqctl pad` write this file (never the daemon).

use crate::map::Tuning;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Which face button confirms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Confirm {
    /// South, except on Nintendo pads, where it is east (their A).
    #[default]
    Auto,
    South,
    East,
}

/// When the on-screen keyboard comes up by itself as a text field takes the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OskAuto {
    /// Never: only by hand (Super+Ctrl+O, the controller, the Control Center).
    Off,
    /// While a controller is in use (one was used in the last few minutes).
    #[default]
    Pad,
    /// Every time (a touchscreen, or a mouse alone).
    Always,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Drive the desktop from a controller at all. Off, the daemon still types for the
    /// on-screen keyboard.
    pub enabled: bool,
    pub pointer_speed: f32,
    pub scroll_speed: f32,
    pub deadzone: f32,
    pub confirm: Confirm,
    /// Stop while a game has focus, so the controller isn't read twice.
    pub pause_in_games: bool,
    /// Window classes always treated as games, on top of what uqpad recognises itself.
    pub games: Vec<String>,
    /// Window classes never treated as games.
    pub not_games: Vec<String>,
    /// Bring the on-screen keyboard up when an app's text field takes the keyboard.
    pub osk_auto: OskAuto,
    /// uqRadial's ring, from the top round clockwise ([`crate::radial`]).
    pub radial: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let t = Tuning::default();
        Config {
            enabled: true,
            pointer_speed: t.pointer_speed,
            scroll_speed: t.scroll_speed,
            deadzone: t.deadzone,
            confirm: Confirm::Auto,
            pause_in_games: true,
            games: Vec::new(),
            not_games: Vec::new(),
            osk_auto: OskAuto::Pad,
            radial: crate::radial::default_ring(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Config {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// The mapper's tuning, for a pad that would confirm with east when left to itself.
    pub fn tuning(&self, pad_confirms_east: bool) -> Tuning {
        Tuning {
            pointer_speed: self.pointer_speed.clamp(0.2, 4.0),
            scroll_speed: self.scroll_speed.clamp(0.2, 4.0),
            deadzone: self.deadzone.clamp(0.02, 0.6),
            confirm_east: match self.confirm {
                Confirm::Auto => pad_confirms_east,
                Confirm::South => false,
                Confirm::East => true,
            },
        }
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
        .join("uq/uqpad.toml")
}

pub fn socket_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("uq/uqpad.sock")
}
