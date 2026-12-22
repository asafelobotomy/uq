//! `[sounds]`: which pack plays, how loud, and which groups and events are on. Set key by key
//! through [`crate::settings::Settings::apply`] (`sounds.*`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::events::{Group, event};
use crate::settings::{SettingError, invalid};

/// The keys of this group, in [`crate::settings::SETTING_KEYS`] order.
pub const SOUND_KEYS: [&str; 6] = [
    "sounds.enabled",
    "sounds.pack",
    "sounds.volume",
    "sounds.clear_voice",
    "sounds.groups",
    "sounds.events",
];

/// At most this many per-event choices are kept.
pub const MAX_EVENT_CHOICES: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundSettings {
    /// Event sounds at all. Off, nothing plays (the speaker test still does).
    pub enabled: bool,
    /// The pack's id (`uq`, `chime`, `freedesktop`, `silent`; see [`super::PACKS`]) or any
    /// installed sound theme's folder name.
    pub pack: String,
    /// Event sounds' loudness, 0 to 100 percent of the output's volume.
    pub volume: u8,
    /// Take background noise out of the microphone (`uq-clear-voice.service`).
    pub clear_voice: bool,
    /// Groups turned away from their default (`{"windows": true}`).
    pub groups: BTreeMap<String, bool>,
    /// Events whose sound was chosen by hand: [`Choice`] text by event name.
    pub events: BTreeMap<String, String>,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            pack: "uq".into(),
            volume: 70,
            clear_voice: false,
            groups: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }
}

/// What one event plays, as stored in `sounds.events`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// The chosen pack's sound (the default for an event that is on).
    Pack,
    /// Nothing.
    None,
    /// This event's sound from another pack.
    FromPack(String),
    /// A sound file of the person's own (an absolute path).
    File(String),
}

impl Choice {
    pub fn parse(s: &str) -> Option<Choice> {
        match s {
            "pack" => Some(Choice::Pack),
            "none" => Some(Choice::None),
            _ => {
                if let Some(id) = s.strip_prefix("pack:") {
                    valid_pack_id(id).then(|| Choice::FromPack(id.to_string()))
                } else if let Some(p) = s.strip_prefix("file:") {
                    valid_sound_file(p).then(|| Choice::File(p.to_string()))
                } else {
                    None
                }
            }
        }
    }
}

/// A pack or sound theme folder name: 1 to 64 of `a-z A-Z 0-9 . _ -`, not starting with a dot.
pub fn valid_pack_id(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && !s.starts_with('.')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// An absolute path to an `.oga`, `.ogg`, `.wav`, `.flac` or `.opus` file, with no `..` parts.
pub fn valid_sound_file(p: &str) -> bool {
    let path = std::path::Path::new(p);
    p.len() <= 1024
        && path.is_absolute()
        && !p.contains('\0')
        && !path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| super::EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A sound name an app may ask for: `a-z 0-9 - _ .`, 1 to 100 characters.
pub fn valid_sound_name(s: &str) -> bool {
    (1..=100).contains(&s.len())
        && s.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
        })
        && !s.starts_with('.')
}

impl SoundSettings {
    /// Whether the group plays.
    pub fn group_on(&self, g: Group) -> bool {
        self.groups.get(g.id()).copied().unwrap_or(g.default_on())
    }

    /// What the event plays. Unknown names (an app's own) play from the pack.
    pub fn choice(&self, name: &str) -> Choice {
        if let Some(c) = self.events.get(name).and_then(|s| Choice::parse(s)) {
            return c;
        }
        match event(name) {
            Some(e) if !e.default_on => Choice::None,
            _ => Choice::Pack,
        }
    }

    /// [`crate::settings::Settings::apply`] for `sounds.*`. `Ok(false)` means the key isn't one.
    pub fn apply(&mut self, key: &str, value: &Value) -> Result<bool, SettingError> {
        match key {
            "sounds.enabled" => {
                self.enabled = value
                    .as_bool()
                    .ok_or_else(|| invalid(key, "expected a boolean"))?;
            }
            "sounds.pack" => {
                self.pack = value
                    .as_str()
                    .filter(|s| valid_pack_id(s))
                    .ok_or_else(|| invalid(key, "expected a sound pack's name"))?
                    .to_string();
            }
            "sounds.volume" => {
                self.volume = value
                    .as_u64()
                    .filter(|n| *n <= 100)
                    .ok_or_else(|| invalid(key, "must be between 0 and 100"))?
                    as u8;
            }
            "sounds.clear_voice" => {
                self.clear_voice = value
                    .as_bool()
                    .ok_or_else(|| invalid(key, "expected a boolean"))?;
            }
            "sounds.groups" => {
                let obj = value
                    .as_object()
                    .ok_or_else(|| invalid(key, "expected an object of group switches"))?;
                let mut out = BTreeMap::new();
                for (id, on) in obj {
                    let g = Group::from_id(id)
                        .ok_or_else(|| invalid(key, format!("unknown group {id:?}")))?;
                    let on = on
                        .as_bool()
                        .ok_or_else(|| invalid(key, "each group takes true or false"))?;
                    // A group left at its default isn't stored.
                    if on != g.default_on() {
                        out.insert(id.clone(), on);
                    }
                }
                self.groups = out;
            }
            "sounds.events" => {
                let obj = value
                    .as_object()
                    .ok_or_else(|| invalid(key, "expected an object of event sounds"))?;
                if obj.len() > MAX_EVENT_CHOICES {
                    return Err(invalid(key, format!("at most {MAX_EVENT_CHOICES} events")));
                }
                let mut out = BTreeMap::new();
                for (name, c) in obj {
                    if !valid_sound_name(name) {
                        return Err(invalid(key, format!("invalid sound name {name:?}")));
                    }
                    let text = c
                        .as_str()
                        .filter(|s| Choice::parse(s).is_some())
                        .ok_or_else(|| {
                            invalid(
                                key,
                                "each event takes pack, none, pack:<name> or file:<path>",
                            )
                        })?;
                    out.insert(name.clone(), text.to_string());
                }
                self.events = out;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
