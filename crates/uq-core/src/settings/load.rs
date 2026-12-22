//! Load-time leniency (spec ruling: loading is lenient, the API is strict) and the per-domain
//! repair of settings that came from a hand-edited or newer `state.toml`.

use super::{
    IdleTimings, MAX_PINNED, SETTING_KEYS, SettingError, Settings, invalid, same_pinned,
    valid_pinned_id,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Load-time leniency: a value that doesn't parse as `T` (wrong type, out of the type's range,
/// or a newer uQ's) loads as `T::default()` instead of failing the whole file.
pub(crate) fn lenient<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    Ok(T::deserialize(Value::deserialize(d)?).unwrap_or_default())
}

/// Per-field load leniency for a flat settings table: a field that doesn't parse as its type
/// loads as its default, with a log line, and the table's other fields are kept.
pub(super) fn lenient_fields<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Serialize + Default,
{
    let v = Value::deserialize(d)?;
    if let Ok(t) = T::deserialize(&v) {
        return Ok(t);
    }
    let (Value::Object(input), Ok(Value::Object(mut kept))) =
        (v, serde_json::to_value(T::default()))
    else {
        tracing::warn!("[STATE-002] state: a settings table is not a table; it uses its defaults");
        return Ok(T::default());
    };
    for (k, val) in input {
        let mut next = kept.clone();
        next.insert(k.clone(), val.clone());
        if T::deserialize(&Value::Object(next.clone())).is_ok() {
            kept = next;
        } else {
            tracing::warn!("[STATE-002] state: dropping {k} = {val}; it uses its default");
        }
    }
    Ok(T::deserialize(Value::Object(kept)).unwrap_or_default())
}

/// Pins load entry by entry: non-strings are dropped here, invalid ids in `validated`.
pub(super) fn lenient_pins<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Array(a) => a
            .into_iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    })
}

/// The API side of load leniency: a lenient parse drops a value it can't read, so every
/// non-null value of `input` must survive into `output` (the parsed section re-serialised).
pub(crate) fn check_kept(
    key: &str,
    input: &Value,
    output: Option<&Value>,
) -> Result<(), SettingError> {
    match (input, output) {
        (Value::Null, _) => Ok(()),
        (Value::Object(i), Some(Value::Object(o))) => i
            .iter()
            .try_for_each(|(k, v)| check_kept(&format!("{key}.{k}"), v, o.get(k))),
        (Value::Object(_), _) | (_, None | Some(Value::Object(_))) => {
            Err(invalid(key, "wrong type or out of range"))
        }
        _ => Ok(()),
    }
}

impl Settings {
    /// Re-validate settings that came from outside (a hand-edited file): each Phase 2 group is
    /// replayed key by key through [`Settings::apply`] from a blank idle table, so the result is
    /// normalised (de-duplicated, rounded) and holds every §2.4 invariant. A key that breaks a
    /// rule takes its default alone; only when the default doesn't fit either (idle ordering)
    /// does its group fall back whole. Other domains are checked whole. Invalid, duplicate and
    /// surplus pins are dropped one by one. Returns what was repaired.
    pub fn validated(&self) -> (Settings, Vec<SettingError>) {
        let json = serde_json::to_value(self).expect("settings serialise");
        let defaults = serde_json::to_value(Settings::default()).expect("settings serialise");
        let lookup = |root: &Value, key: &str| {
            key.split('.')
                .try_fold(root, |v, part| v.get(part))
                .cloned()
                .unwrap_or(Value::Null)
        };
        let mut errors = Vec::new();
        let mut out = Settings {
            idle: IdleTimings {
                dim: None,
                lock: None,
                screen_off: None,
                suspend_battery: None,
                suspend_ac: None,
                ..IdleTimings::default()
            },
            ..Settings::default()
        };
        let pins: Vec<String> =
            self.pinned
                .iter()
                .filter(|id| valid_pinned_id(id))
                .fold(Vec::new(), |mut acc, id| {
                    if !acc.iter().any(|e| same_pinned(e, id)) {
                        acc.push(id.clone());
                    }
                    acc
                });
        if pins.len() != self.pinned.len() || pins.len() > MAX_PINNED {
            errors.push(invalid(
                "pinned",
                "dropped invalid, duplicate or surplus pins",
            ));
        }
        out.pinned = pins.into_iter().take(MAX_PINNED).collect();
        for group in [
            "weather_location",
            "idle",
            "notif",
            "privacy",
            "mouse",
            "night",
            "a11y",
            "pointer",
            "brightness",
            "sounds",
            "quick",
            "lockscreen",
            "corners",
        ] {
            let mut next = out.clone();
            let replay = SETTING_KEYS
                .iter()
                .filter(|k| k.split('.').next() == Some(group))
                .try_for_each(|key| {
                    next.apply(key, lookup(&json, key)).or_else(|e| {
                        errors.push(e);
                        next.apply(key, lookup(&defaults, key))
                    })
                });
            match replay {
                Ok(()) => out = next,
                Err(_) => {
                    let d = Settings::default();
                    match group {
                        "weather_location" => out.weather_location = d.weather_location,
                        "idle" => out.idle = d.idle,
                        "notif" => out.notif = d.notif,
                        "privacy" => out.privacy = d.privacy,
                        "night" => out.night = d.night,
                        "a11y" => out.a11y = d.a11y,
                        "pointer" => out.pointer = d.pointer,
                        "brightness" => out.brightness = d.brightness,
                        "sounds" => out.sounds = d.sounds,
                        "quick" => out.quick = d.quick,
                        "lockscreen" => out.lockscreen = d.lockscreen,
                        "corners" => out.corners = d.corners,
                        _ => out.mouse = d.mouse,
                    }
                }
            }
        }
        match self.appearance.validate() {
            Ok(()) => out.appearance = self.appearance.clone(),
            Err(e) => errors.push(e),
        }
        match self.wallpaper.validate() {
            Ok(()) => out.wallpaper = self.wallpaper.clone(),
            Err(e) => errors.push(e),
        }
        match self.look.clone().normalised() {
            Ok(l) => out.look = l,
            Err(e) => errors.push(e),
        }
        match self.layout_options.clone().normalised() {
            Ok(l) => out.layout_options = l,
            Err(e) => errors.push(e),
        }
        out.shell = self.shell.clone().sanitised();
        if out.shell.bar.is_none() {
            out.shell.bar = Some(super::BarLayout::from_islands(
                &out.shell.islands,
                out.weather_location.is_some(),
            ));
        }
        let (monitors, repaired) = self.monitors.clone().sanitised();
        errors.extend(repaired);
        out.monitors = monitors;
        let (input, repaired) = self.input.clone().sanitised();
        errors.extend(repaired);
        out.input = input;
        out.ui = self.ui.clone();
        (out, errors)
    }
}
