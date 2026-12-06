//! The whole picture Settings › Sound › Sounds and `uqctl sound list` show: the packs (and
//! whether each is installed), the groups and every event with its choice and the file it plays.

use serde_json::{Value, json};

use super::{EVENTS, Group, PACKS, SoundSettings, Themes, resolve};

/// `{enabled, pack, volume, packs, groups, events, themes}`; an event's `choice` is what
/// `sounds.events` holds for it, or `pack`/`none` by its default, and `file` is null when silent.
pub fn catalog(s: &SoundSettings, themes: &Themes) -> Value {
    let packs: Vec<Value> = PACKS
        .iter()
        .map(|p| {
            let installed = p.theme.is_empty() || themes.has(p.theme);
            json!({"id": p.id, "label": p.label, "blurb": p.blurb, "installed": installed})
        })
        .collect();
    let groups: Vec<Value> = Group::ALL
        .iter()
        .map(|g| {
            json!({"id": g.id(), "label": g.label(), "on": s.group_on(*g), "default_on": g.default_on()})
        })
        .collect();
    let events: Vec<Value> = EVENTS
        .iter()
        .map(|e| {
            let default = if e.default_on { "pack" } else { "none" };
            json!({
                "name": e.name,
                "label": e.label,
                "group": e.group.id(),
                "default": default,
                "choice": s.events.get(e.name).cloned().unwrap_or_else(|| default.into()),
                "file": resolve(s, themes, e.name).map(|p| p.display().to_string()),
            })
        })
        .collect();
    json!({
        "enabled": s.enabled, "pack": s.pack, "volume": s.volume,
        "packs": packs, "groups": groups, "events": events,
        "themes": themes.installed(),
    })
}
