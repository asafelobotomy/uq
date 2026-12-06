//! Making the choice desktop-wide: GNOME's sound settings (GTK 3 and 4, libcanberra) and KDE's
//! `kdeglobals` both name `uq-custom`, so every app that plays event sounds plays uQ's.

use std::path::Path;

use super::events::Group;
use super::settings::SoundSettings;
use super::theme::CUSTOM_THEME;
use crate::atomic::atomic_write;
use crate::desktop_entry::set_key;

const SCHEMA: &str = "org.gnome.desktop.sound";

/// Whether any event sound may play at all.
pub fn sounds_on(s: &SoundSettings) -> bool {
    s.enabled && s.pack != "silent"
}

/// `[schema, key, value]` for every gsettings key uQ sets for sounds.
pub fn gsettings_commands(s: &SoundSettings) -> Vec<[String; 3]> {
    let on = sounds_on(s);
    [
        ("theme-name", CUSTOM_THEME.to_string()),
        ("event-sounds", on.to_string()),
        (
            "input-feedback-sounds",
            (on && s.group_on(Group::Interface)).to_string(),
        ),
    ]
    .into_iter()
    .map(|(k, v)| [SCHEMA.to_string(), k.to_string(), v])
    .collect()
}

/// `kdeglobals` text with `[Sounds] Theme=uq-custom` (and `Enable`), the rest kept.
pub fn with_kde_sounds(existing: &str, s: &SoundSettings) -> String {
    let t = set_key(existing, "Sounds", "Theme", CUSTOM_THEME);
    set_key(
        &t,
        "Sounds",
        "Enable",
        if sounds_on(s) { "true" } else { "false" },
    )
}

/// Write the KDE keys into `kdeglobals` when they differ. `Ok(true)` when the file changed.
pub fn sync_kdeglobals(path: &Path, s: &SoundSettings) -> std::io::Result<bool> {
    let existing = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let next = with_kde_sounds(&existing, s);
    if next == existing {
        return Ok(false);
    }
    atomic_write(path, &next)?;
    Ok(true)
}
