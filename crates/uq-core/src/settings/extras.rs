//! Night light, accessibility and pointer behaviour: person-wide groups set key by key through
//! [`Settings::apply`] (`night.*`, `a11y.*`, `pointer.*`).

use super::{SettingError, Settings, as_bool, as_ranged_f64, invalid};
use jiff::civil::Time;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// When the night light is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NightSchedule {
    /// All day, for as long as it is turned on.
    Always,
    /// Sunset to sunrise at the weather location; the custom hours when there is none.
    #[default]
    Sun,
    /// From `from` until `to`.
    Custom,
}

/// Warm colours in the evening (`[night]`): uqd drives hyprsunset from this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NightLight {
    pub enabled: bool,
    /// Colour temperature in kelvin while it is on, 1000 (warmest) to 6000.
    pub temperature: u16,
    pub schedule: NightSchedule,
    /// Local `HH:MM` the custom hours start and end at; they may wrap midnight. The same time
    /// twice is an empty window: never on.
    pub from: String,
    pub to: String,
}

impl NightLight {
    pub const TEMPERATURE: std::ops::RangeInclusive<u16> = 1000..=6000;

    /// `from` and `to` as times; `None` when either can't be read.
    pub fn hours(&self) -> Option<(Time, Time)> {
        Some((parse_hhmm(&self.from)?, parse_hhmm(&self.to)?))
    }
}

impl Default for NightLight {
    fn default() -> Self {
        Self {
            enabled: false,
            temperature: 4000,
            schedule: NightSchedule::Sun,
            from: "20:00".into(),
            to: "06:00".into(),
        }
    }
}

/// Exactly `HH:MM`, 00:00 to 23:59.
pub fn parse_hhmm(s: &str) -> Option<Time> {
    (s.len() == 5)
        .then(|| Time::strptime("%H:%M", s).ok())
        .flatten()
}

/// A whole-screen colour filter (`decoration:screen_shader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFilter {
    #[default]
    Off,
    Greyscale,
    Inverted,
    /// Help telling red from green apart (red-weak).
    Protanopia,
    /// Help telling red from green apart (green-weak).
    Deuteranopia,
    /// Help telling blue from yellow apart.
    Tritanopia,
}

impl ColorFilter {
    pub const NAMES: &str = "off, greyscale, inverted, protanopia, deuteranopia or tritanopia";

    /// The shader file's name under `shaders/`, without `.frag`; `None` for no filter.
    pub fn shader(self) -> Option<&'static str> {
        match self {
            ColorFilter::Off => None,
            ColorFilter::Greyscale => Some("greyscale"),
            ColorFilter::Inverted => Some("inverted"),
            ColorFilter::Protanopia => Some("protanopia"),
            ColorFilter::Deuteranopia => Some("deuteranopia"),
            ColorFilter::Tritanopia => Some("tritanopia"),
        }
    }
}

/// Accessibility (`[a11y]`). Text size, pointer size and reduce motion live with the settings
/// they belong to (`appearance`, `ui`); the Accessibility page only shows them together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct A11y {
    /// Screen zoom, 1 (off) to 8 times (`cursor:zoom_factor`).
    pub zoom: f64,
    pub color_filter: ColorFilter,
    /// The shell's on-screen keyboard is up, now and at every login. The shell reads it;
    /// Hyprland's config doesn't change with it.
    pub screen_keyboard: bool,
}

impl Default for A11y {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            color_filter: ColorFilter::Off,
            screen_keyboard: false,
        }
    }
}

/// How the pointer behaves, for every pointing device (`[pointer]`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PointerSettings {
    /// A window takes the keyboard when the pointer moves onto it (`input:follow_mouse = 1`);
    /// off is click to focus (base.lua's 2).
    pub focus_follows: bool,
    /// Hide the pointer while keys are pressed (`cursor:hide_on_key_press`).
    pub hide_while_typing: bool,
    /// Hide the pointer after this many seconds without moving it, 1 to 600
    /// (`cursor:inactive_timeout`); `None` never hides it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_after: Option<u16>,
}

/// The brightness of desktop monitors (`[brightness]`), which `uqctl brightness` changes over the
/// video cable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Brightness {
    /// The monitors uQ may change, by the id in [`crate::ddc::Screen`]. Empty until one is turned
    /// on by hand: a few monitors handle these commands badly.
    pub screens: Vec<String>,
    /// The keys and the main slider change every screen together.
    pub linked: bool,
}

impl Brightness {
    pub const MAX_SCREENS: usize = 32;
    pub const MAX_ID_CHARS: usize = 200;
}

impl Default for Brightness {
    fn default() -> Self {
        Self {
            screens: Vec::new(),
            linked: true,
        }
    }
}

/// The keys of these groups, in [`super::SETTING_KEYS`] order.
pub const EXTRA_KEYS: [&str; 13] = [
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
    "brightness.screens",
    "brightness.linked",
];

fn as_hhmm(key: &str, v: &Value) -> Result<String, SettingError> {
    v.as_str()
        .filter(|s| parse_hhmm(s).is_some())
        .map(str::to_string)
        .ok_or_else(|| invalid(key, "expected a time like 20:00"))
}

/// Monitor ids: plain text, each once.
fn as_screens(key: &str, v: &Value) -> Result<Vec<String>, SettingError> {
    let list = v
        .as_array()
        .filter(|a| a.len() <= Brightness::MAX_SCREENS)
        .ok_or_else(|| {
            let max = Brightness::MAX_SCREENS;
            invalid(key, format!("expected a list of at most {max} monitors"))
        })?;
    let mut out: Vec<String> = Vec::with_capacity(list.len());
    for item in list {
        let id = item
            .as_str()
            .filter(|s| !s.is_empty() && super::clean_text(s, Brightness::MAX_ID_CHARS) == *s)
            .ok_or_else(|| invalid(key, "not a monitor's id"))?;
        if !out.iter().any(|o| o == id) {
            out.push(id.to_string());
        }
    }
    Ok(out)
}

impl Settings {
    /// [`Settings::apply`] for the keys of this file. `Ok(false)` means the key isn't one.
    pub(super) fn apply_extra(&mut self, key: &str, value: &Value) -> Result<bool, SettingError> {
        match key {
            "night.enabled" => self.night.enabled = as_bool(key, value)?,
            "night.temperature" => {
                let (lo, hi) = NightLight::TEMPERATURE.into_inner();
                self.night.temperature = value
                    .as_u64()
                    .and_then(|n| u16::try_from(n).ok())
                    .filter(|n| NightLight::TEMPERATURE.contains(n))
                    .ok_or_else(|| invalid(key, format!("must be between {lo} and {hi}")))?;
            }
            "night.schedule" => {
                self.night.schedule = serde_json::from_value(value.clone())
                    .map_err(|_| invalid(key, "expected always, sun or custom"))?;
            }
            "night.from" => self.night.from = as_hhmm(key, value)?,
            "night.to" => self.night.to = as_hhmm(key, value)?,
            "a11y.zoom" => self.a11y.zoom = as_ranged_f64(key, value, 1.0, 8.0)?,
            "a11y.color_filter" => {
                self.a11y.color_filter = serde_json::from_value(value.clone())
                    .map_err(|_| invalid(key, format!("expected {}", ColorFilter::NAMES)))?;
            }
            "a11y.screen_keyboard" => self.a11y.screen_keyboard = as_bool(key, value)?,
            "pointer.focus_follows" => self.pointer.focus_follows = as_bool(key, value)?,
            "pointer.hide_while_typing" => self.pointer.hide_while_typing = as_bool(key, value)?,
            "pointer.hide_after" => {
                self.pointer.hide_after = if value.is_null() {
                    None
                } else {
                    Some(
                        value
                            .as_u64()
                            .and_then(|n| u16::try_from(n).ok())
                            .filter(|n| (1..=600).contains(n))
                            .ok_or_else(|| invalid(key, "must be between 1 and 600"))?,
                    )
                };
            }
            "brightness.screens" => self.brightness.screens = as_screens(key, value)?,
            "brightness.linked" => self.brightness.linked = as_bool(key, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
