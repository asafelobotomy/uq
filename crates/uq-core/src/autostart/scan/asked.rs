//! Entries an app asked for: the Background portal's `RequestBackground` (autostart) writes
//! `~/.config/autostart/<app id>.desktop` with `X-XDP-Autostart=<app id>`, and a Flatpak app's
//! file also carries `X-Flatpak=<app id>`.
//!
//! The portal writes only `Type`, `Name`, the id key and, when the app gave one, `Exec` (and
//! `DBusActivatable`). So an asked-for entry with no `Exec` is started the way the app itself is:
//! by D-Bus activation when it says so, else with its own installed desktop file's command. Its
//! icon comes from that file too.

use crate::desktop_entry::{Entry, read_entry, valid_desktop_id};
use std::path::PathBuf;

/// Finds an installed app's desktop file (path and capped text) by desktop id.
pub type Apps<'a> = &'a dyn Fn(&str) -> Option<(PathBuf, String)>;

/// The app id the entry was asked for by, when it is a usable desktop id.
pub fn asked_id(e: &Entry) -> Option<&str> {
    e.asked_by
        .as_deref()
        .map(str::trim)
        .filter(|id| valid_desktop_id(&format!("{id}.desktop")))
}

/// The installed desktop entry of the app that asked, with its path.
pub fn own_entry(e: &Entry, apps: Apps) -> Option<(PathBuf, Entry)> {
    let id = asked_id(e)?;
    let (path, text) = apps(&format!("{id}.desktop"))?;
    let own = read_entry(&text);
    (!own.hidden).then_some((path, own))
}

/// The command for an asked-for entry that has no `Exec`: `gapplication launch <id>` for a
/// D-Bus activatable app, else `None` (the caller uses the app's own file).
pub fn activation_argv(e: &Entry) -> Option<Vec<String>> {
    if e.exec.is_some() || !e.dbus_activatable {
        return None;
    }
    let id = asked_id(e)?;
    Some(vec!["gapplication".into(), "launch".into(), id.to_string()])
}
