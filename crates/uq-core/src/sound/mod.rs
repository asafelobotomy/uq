//! Event sounds (Settings › Sound › Sounds): the events uQ names, the packs it ships, the
//! person's choices, finding the file a sound name plays, and playing it.

mod catalog;
mod custom;
mod desktop;
mod events;
mod group;
mod play;
mod settings;
mod theme;

pub use catalog::catalog;
pub use custom::{SILENCE, custom_theme_files, write_custom_theme};
pub use desktop::{gsettings_commands, sounds_on, sync_kdeglobals, with_kde_sounds};
pub use events::{EVENTS, Event, Group, event};
pub use play::{PlayError, play_file, volume_factor};
pub use settings::{
    Choice, MAX_EVENT_CHOICES, SOUND_KEYS, SoundSettings, valid_pack_id, valid_sound_file,
    valid_sound_name,
};
pub use theme::{CUSTOM_THEME, EXTENSIONS, FALLBACK_THEME, Themes, is_sound_file, names_to_try};

use std::path::PathBuf;

/// One pack Settings offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    /// What `sounds.pack` stores.
    pub id: &'static str,
    /// The sound theme folder it plays from; "" for Silent.
    pub theme: &'static str,
    pub label: &'static str,
    pub blurb: &'static str,
}

/// The packs, in the order Settings shows them. The six `uq*` themes come with uQ itself;
/// freedesktop with `sound-theme-freedesktop`.
pub const PACKS: [Pack; 8] = [
    Pack {
        id: "uq",
        theme: "uq",
        label: "uQ",
        blurb: "Soft, short pings and pops",
    },
    Pack {
        id: "chime",
        theme: "uq-chime",
        label: "Chime",
        blurb: "Tuned marimba, glockenspiel and kalimba notes",
    },
    Pack {
        id: "calm",
        theme: "uq-calm",
        label: "Calm",
        blurb: "Water drops, wind chimes and wood",
    },
    Pack {
        id: "desk",
        theme: "uq-desk",
        label: "Desk",
        blurb: "Paper, book pages, latches and a typewriter bell",
    },
    Pack {
        id: "retro",
        theme: "uq-retro",
        label: "Retro",
        blurb: "8-bit blips, coins and power-ups",
    },
    Pack {
        id: "signal",
        theme: "uq-signal",
        label: "Signal",
        blurb: "Synthetic beeps, chirps and glitches",
    },
    Pack {
        id: "freedesktop",
        theme: "freedesktop",
        label: "Freedesktop",
        blurb: "The standard Linux sounds (not part of uQ)",
    },
    Pack {
        id: "silent",
        theme: "",
        label: "Silent",
        blurb: "No event sounds",
    },
];

/// The sound theme a pack id plays from: a listed pack's theme, else the id itself (any
/// installed sound theme can be chosen). `None` for Silent.
pub fn pack_theme(id: &str) -> Option<&str> {
    match PACKS.iter().find(|p| p.id == id) {
        Some(p) if p.theme.is_empty() => None,
        Some(p) => Some(p.theme),
        None => Some(id),
    }
}

/// The file to play for `name` under these settings, or `None` when it should stay silent:
/// sounds off, Silent, the event's group off, or the event set to None.
pub fn resolve(s: &SoundSettings, themes: &Themes, name: &str) -> Option<PathBuf> {
    if !s.enabled || !valid_sound_name(name) {
        return None;
    }
    if let Some(e) = event(name)
        && !s.group_on(e.group)
    {
        return None;
    }
    match s.choice(name) {
        Choice::None => None,
        Choice::File(p) => {
            let p = PathBuf::from(p);
            is_sound_file(&p).then_some(p)
        }
        Choice::FromPack(id) => themes.lookup(pack_theme(&id)?, name),
        Choice::Pack => themes.lookup(pack_theme(&s.pack)?, name),
    }
}

/// The file a pack plays for `name`, whatever is switched on: for preview buttons.
pub fn preview(themes: &Themes, pack: &str, name: &str) -> Option<PathBuf> {
    if !valid_sound_name(name) {
        return None;
    }
    themes.lookup(pack_theme(pack)?, name)
}

#[cfg(test)]
mod tests;
