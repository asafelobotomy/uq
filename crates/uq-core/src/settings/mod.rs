//! Validated user settings (spec §2.4): the model, its defaults, and per-key validation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) use load::{check_kept, lenient};

mod appearance;
pub mod bar;
mod extras;
mod input;
mod layouts;
mod load;
mod look;
mod monitors;
pub mod provenance;
mod shell;
mod wallpaper;
pub use appearance::{Accent, Appearance, FontRendering, Hinting, Subpixel, valid_theme_name};
pub use bar::{BarEdit, BarItem, BarLayout, BarOptions, ClockStyle};
pub use extras::{
    A11y, ColorFilter, EXTRA_KEYS, NightLight, NightSchedule, PointerSettings, parse_hhmm,
};
pub use input::{
    CapsLock, ClickMethod, ComposeKey, DeviceOverride, InputSettings, KbLayout, KeyboardSettings,
    ScrollMethod, ThirdLevel, TouchpadSettings, input_summary, valid_device_name, valid_layout,
    valid_switch_combo, valid_variant,
};
pub use layouts::{
    DwindleOptions, ForceSplit, LayoutOptions, MasterOptions, NewStatus, Orientation,
    ScrollingOptions, repair_rules, rule_selector, set_rule,
};
pub use look::{Look, WindowAnimation, WorkspaceAnimation};
pub use monitors::plan;
pub(crate) use monitors::summary::summary as monitors_summary;
pub use monitors::{
    BarChoice, BarShow, LiveOutput, ManualSlot, MonitorId, MonitorProfile, Monitors, OutputConfig,
    Position, SavedOutput, Strategy, WorkspacePlan, clean_name, clean_text, clean_text_spaced,
    counts_in_sets, parse_live, stays_visible, valid_mode, valid_output_name, valid_profile_id,
};
pub use shell::{
    BUILTIN_PROVIDERS, DateFormat, EdgeStyle, EscClose, Islands, ProviderPref, ShellSettings,
    TempUnit, provider_enabled, provider_order, valid_terminal,
};
pub use wallpaper::{Fit, Wallpaper, WallpaperEntry, WallpaperRule};
mod groups;
pub use groups::*;

/// Every key `Settings::apply` accepts; anything else is rejected.
pub const SETTING_KEYS: [&str; 39] = [
    "pinned",
    "weather_location",
    "idle.dim",
    "idle.lock",
    "idle.screen_off",
    "idle.suspend_battery",
    "idle.suspend_ac",
    "idle.locked_screen_off",
    "idle.media_blocks_lock",
    "notif.backend",
    "notif.show_summary",
    "privacy.public_ip_lookup",
    "privacy.record_launches",
    "privacy.indicator",
    "mouse.sensitivity",
    "mouse.accel_profile",
    "mouse.natural_scroll",
    "mouse.left_handed",
    "mouse.scroll_factor",
    "ui.reduce_motion",
    "ui.print_action",
    "ui.highlight_changed",
    "shell.clock_24h",
    "night.enabled",
    "night.temperature",
    "night.schedule",
    "night.from",
    "night.to",
    "a11y.zoom",
    "a11y.color_filter",
    "a11y.screen_keyboard",
    "pointer.focus_follows",
    "pointer.hide_while_typing",
    "pointer.hide_after",
    "sounds.enabled",
    "sounds.pack",
    "sounds.volume",
    "sounds.groups",
    "sounds.events",
];

/// Keys that change Hyprland's config: uqd renders, verifies and reloads for these instead of
/// taking the light commit path. `ui.reduce_motion` turns Hyprland's animations off; the
/// night light (`night.*`) is hyprsunset's, not Hyprland's config. `ui.highlight_changed` is in
/// `tokens.json`, which is rendered with it.
pub fn renders_config(key: &str) -> bool {
    key.starts_with("mouse.")
        || (key.starts_with("a11y.") && key != "a11y.screen_keyboard")
        || key.starts_with("pointer.")
        || key == "ui.reduce_motion"
        || key == "ui.highlight_changed"
}

/// Whole-section domains handled by [`Settings::section`] / [`Settings::set_section`].
pub const SECTION_DOMAINS: [&str; 13] = [
    "appearance",
    "wallpaper",
    "look",
    "layouts",
    "shell",
    "monitors",
    "input",
    "rules",
    "env",
    "compat",
    "autostart",
    "keybinds",
    "integration_rules",
];

/// Sections that change rendered config (theme env, Qt style, cursor, Hyprland look and
/// layouts, input): uqd re-renders for these. `monitors` is not one: uqd applies it through
/// `ApplyMonitors`, with a revert window, and refuses `SetSection("monitors")`. Nor is
/// `autostart`: uqd's file sync and runner read it, and nothing is rendered.
pub fn renders_section(domain: &str) -> bool {
    matches!(
        domain,
        "appearance"
            | "look"
            | "layouts"
            | "input"
            | "rules"
            | "env"
            | "compat"
            | "keybinds"
            | "integration_rules"
    )
}

const MAX_PINNED: usize = 32;
const MAX_NAME_CHARS: usize = 100;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SettingError {
    #[error("unknown setting key {0:?}")]
    UnknownKey(String),
    #[error("invalid value for {key}: {reason}")]
    Invalid { key: String, reason: String },
}

/// Every domain loads leniently (a wrong-typed or newer value costs only that field in the flat
/// groups and the domains that are lenient per field, else that domain), so a bad value never
/// fails the whole file.
/// [`Settings::validated`] then repairs values that parse but break a rule, per domain.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(deserialize_with = "load::lenient_pins")]
    pub pinned: Vec<String>,
    #[serde(deserialize_with = "lenient")]
    pub weather_location: Option<Location>,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub idle: IdleTimings,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub notif: NotifSettings,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub privacy: PrivacySettings,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub mouse: MouseSettings,
    #[serde(deserialize_with = "lenient")]
    pub appearance: Appearance,
    #[serde(deserialize_with = "lenient")]
    pub wallpaper: Wallpaper,
    #[serde(deserialize_with = "lenient")]
    pub look: Look,
    /// Default layout and per-layout options (`[layout_options]`; `[layouts]` holds the
    /// workspace rules in `State`).
    #[serde(deserialize_with = "lenient")]
    pub layout_options: LayoutOptions,
    #[serde(deserialize_with = "lenient")]
    pub shell: ShellSettings,
    #[serde(deserialize_with = "lenient")]
    pub monitors: Monitors,
    /// Keyboard, touchpad and per-device options (`[input]`). The section's `mouse` part is
    /// `mouse` above, not stored here.
    #[serde(deserialize_with = "lenient")]
    pub input: InputSettings,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub ui: UiSettings,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub night: NightLight,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub a11y: A11y,
    #[serde(deserialize_with = "load::lenient_fields")]
    pub pointer: PointerSettings,
    /// Event sounds: the pack, loudness and per-group and per-event choices (`[sounds]`).
    #[serde(deserialize_with = "load::lenient_fields")]
    pub sounds: crate::sound::SoundSettings,
}

pub(crate) fn invalid(key: &str, reason: impl Into<String>) -> SettingError {
    SettingError::Invalid {
        key: key.to_string(),
        reason: reason.into(),
    }
}

/// Reject keys of the JSON object `v` that are not in `known` (non-objects are left to serde).
pub(crate) fn check_known(key: &str, v: &Value, known: &[&str]) -> Result<(), SettingError> {
    if let Some(obj) = v.as_object()
        && let Some(k) = obj.keys().find(|k| !known.contains(&k.as_str()))
    {
        return Err(invalid(key, format!("unknown field {k:?}")));
    }
    Ok(())
}

fn as_bool(key: &str, v: &Value) -> Result<bool, SettingError> {
    v.as_bool()
        .ok_or_else(|| invalid(key, "expected a boolean"))
}

fn as_secs(key: &str, v: &Value, lo: u32, hi: u32) -> Result<u32, SettingError> {
    let n = v
        .as_u64()
        .ok_or_else(|| invalid(key, "expected a whole number of seconds"))?;
    if n < u64::from(lo) || n > u64::from(hi) {
        return Err(invalid(key, format!("must be between {lo} and {hi}")));
    }
    Ok(n as u32)
}

fn as_opt_secs(key: &str, v: &Value) -> Result<Option<u32>, SettingError> {
    if v.is_null() {
        Ok(None)
    } else {
        as_secs(key, v, 30, 86400).map(Some)
    }
}

/// `^[A-Za-z0-9._-]{1,128}(\.desktop)?$`
pub fn valid_pinned_id(s: &str) -> bool {
    fn base(s: &str) -> bool {
        (1..=128).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }
    base(s) || s.strip_suffix(".desktop").is_some_and(base)
}

/// Whether two pinned ids name the same app: `x` and `x.desktop` do, as in the shell's dock
/// (`dock.js` `sameApp`). Only one `.desktop` is added, so Quickshell's `org.telegram.desktop`
/// (for `org.telegram.desktop.desktop`) matches that file and not `org.telegram`.
pub fn same_pinned(a: &str, b: &str) -> bool {
    a == b || a.strip_suffix(".desktop") == Some(b) || b.strip_suffix(".desktop") == Some(a)
}

fn as_ranged_f64(key: &str, v: &Value, lo: f64, hi: f64) -> Result<f64, SettingError> {
    let n = v
        .as_f64()
        .filter(|n| n.is_finite())
        .ok_or_else(|| invalid(key, "expected a number"))?;
    if !(lo..=hi).contains(&n) {
        return Err(invalid(key, format!("must be between {lo} and {hi}")));
    }
    Ok(round2(n))
}

pub fn round2(x: f64) -> f64 {
    // `+ 0.0` turns -0.0 into 0.0 so JSON and Lua never print a signed zero.
    (x * 100.0).round() / 100.0 + 0.0
}

impl Settings {
    /// One whole section as JSON. `layouts` also needs the workspace rules, so it goes through
    /// `State::section`.
    pub fn section(&self, domain: &str) -> Result<Value, SettingError> {
        let v = match domain {
            "appearance" => serde_json::to_value(&self.appearance),
            "wallpaper" => serde_json::to_value(&self.wallpaper),
            "look" => serde_json::to_value(&self.look),
            "shell" => serde_json::to_value(&self.shell),
            "monitors" => serde_json::to_value(&self.monitors),
            "input" => Ok(self.input_section()),
            _ => return Err(SettingError::UnknownKey(domain.to_string())),
        };
        Ok(v.expect("settings serialise"))
    }

    /// Replace a whole section. Unknown fields are rejected; on error `self` is unchanged.
    pub fn set_section(&mut self, domain: &str, value: Value) -> Result<(), SettingError> {
        match domain {
            "appearance" => {
                check_known(domain, &value, &Appearance::FIELDS)?;
                let a: Appearance =
                    serde_json::from_value(value).map_err(|e| invalid(domain, e.to_string()))?;
                a.validate()?;
                self.appearance = a;
            }
            "wallpaper" => {
                Wallpaper::check_keys(&value)?;
                let w: Wallpaper =
                    serde_json::from_value(value).map_err(|e| invalid(domain, e.to_string()))?;
                w.validate()?;
                self.wallpaper = w;
            }
            "look" => {
                check_known(domain, &value, &Look::FIELDS)?;
                let l: Look = serde_json::from_value(value.clone())
                    .map_err(|e| invalid(domain, e.to_string()))?;
                let parsed = serde_json::to_value(&l).expect("settings serialise");
                check_kept(domain, &value, Some(&parsed))?;
                self.look = l.normalised()?;
            }
            "shell" => {
                let mut sh = ShellSettings::from_section(&value)?;
                if sh.bar.is_none() {
                    sh.bar = self.shell.bar.clone();
                }
                self.shell = sh;
            }
            "monitors" => self.monitors = Monitors::from_section(&value)?,
            "input" => self.set_input(&value)?,
            _ => return Err(SettingError::UnknownKey(domain.to_string())),
        }
        Ok(())
    }

    /// Validate and apply one setting. On error `self` is left unchanged.
    pub fn apply(&mut self, key: &str, value: Value) -> Result<(), SettingError> {
        let mut next = self.clone();
        match key {
            "pinned" => {
                let arr = value
                    .as_array()
                    .ok_or_else(|| invalid(key, "expected an array"))?;
                if arr.len() > MAX_PINNED {
                    return Err(invalid(key, format!("at most {MAX_PINNED} entries")));
                }
                let mut out: Vec<String> = Vec::with_capacity(arr.len());
                for item in arr {
                    let id = item
                        .as_str()
                        .ok_or_else(|| invalid(key, "entries must be strings"))?;
                    if !valid_pinned_id(id) {
                        return Err(invalid(key, format!("invalid desktop id {id:?}")));
                    }
                    if !out.iter().any(|e| same_pinned(e, id)) {
                        out.push(id.to_string());
                    }
                }
                next.pinned = out;
            }
            "weather_location" => {
                next.weather_location = if value.is_null() {
                    None
                } else {
                    let loc: Location =
                        serde_json::from_value(value).map_err(|e| invalid(key, e.to_string()))?;
                    if loc.name.chars().count() > MAX_NAME_CHARS {
                        return Err(invalid(
                            key,
                            format!("name over {MAX_NAME_CHARS} characters"),
                        ));
                    }
                    if !loc.lat.is_finite() || !(-90.0..=90.0).contains(&loc.lat) {
                        return Err(invalid(key, "lat must be within [-90, 90]"));
                    }
                    if !loc.lon.is_finite() || !(-180.0..=180.0).contains(&loc.lon) {
                        return Err(invalid(key, "lon must be within [-180, 180]"));
                    }
                    Some(Location {
                        name: loc.name,
                        lat: round2(loc.lat),
                        lon: round2(loc.lon),
                    })
                };
            }
            "idle.dim" => next.idle.dim = as_opt_secs(key, &value)?,
            "idle.lock" => next.idle.lock = as_opt_secs(key, &value)?,
            "idle.screen_off" => next.idle.screen_off = as_opt_secs(key, &value)?,
            "idle.suspend_battery" => next.idle.suspend_battery = as_opt_secs(key, &value)?,
            "idle.suspend_ac" => next.idle.suspend_ac = as_opt_secs(key, &value)?,
            "idle.locked_screen_off" => {
                next.idle.locked_screen_off = as_secs(key, &value, 10, 600)?;
            }
            "idle.media_blocks_lock" => next.idle.media_blocks_lock = as_bool(key, &value)?,
            "notif.backend" => {
                next.notif.backend = serde_json::from_value(value).map_err(|_| {
                    invalid(key, "expected auto, notifi, builtin, swaync, mako or dunst")
                })?;
            }
            "notif.show_summary" => next.notif.show_summary = as_bool(key, &value)?,
            "privacy.public_ip_lookup" => next.privacy.public_ip_lookup = as_bool(key, &value)?,
            "privacy.record_launches" => next.privacy.record_launches = as_bool(key, &value)?,
            "privacy.indicator" => next.privacy.indicator = as_bool(key, &value)?,
            "mouse.sensitivity" => {
                next.mouse.sensitivity = as_ranged_f64(key, &value, -1.0, 1.0)?;
            }
            "mouse.accel_profile" => {
                next.mouse.accel_profile = serde_json::from_value(value)
                    .map_err(|_| invalid(key, "expected default, adaptive or flat"))?;
            }
            "mouse.natural_scroll" => next.mouse.natural_scroll = as_bool(key, &value)?,
            "mouse.left_handed" => next.mouse.left_handed = as_bool(key, &value)?,
            "mouse.scroll_factor" => {
                next.mouse.scroll_factor = as_ranged_f64(key, &value, 0.1, 10.0)?;
            }
            "ui.reduce_motion" => next.ui.reduce_motion = as_bool(key, &value)?,
            "ui.highlight_changed" => next.ui.highlight_changed = as_bool(key, &value)?,
            "ui.print_action" => {
                next.ui.print_action = serde_json::from_value(value)
                    .map_err(|_| invalid(key, "expected region, screen or window"))?;
            }
            // The clock island's own switch (the bar writes it; Settings writes the section).
            "shell.clock_24h" => next.shell.clock_24h = as_bool(key, &value)?,
            _ if next.apply_extra(key, &value)? => {}
            _ if next.sounds.apply(key, &value)? => {}
            _ => return Err(SettingError::UnknownKey(key.to_string())),
        }
        if key.starts_with("idle.") {
            let i = &next.idle;
            let enabled: Vec<u32> = [i.dim, i.lock, i.screen_off, i.suspend_battery]
                .into_iter()
                .flatten()
                .collect();
            if !enabled.windows(2).all(|w| w[0] < w[1]) {
                return Err(invalid(
                    key,
                    "enabled stages must be strictly increasing (dim < lock < screen_off < suspend_battery)",
                ));
            }
            // Plugged in, the computer suspends after the screen stages too.
            let before = [i.dim, i.lock, i.screen_off].into_iter().flatten().max();
            if let (Some(ac), Some(b)) = (i.suspend_ac, before)
                && ac <= b
            {
                return Err(invalid(
                    key,
                    "suspend while plugged in must come after dim, lock and screen off",
                ));
            }
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
