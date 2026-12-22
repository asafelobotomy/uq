//! The small setting groups: location, idle, notifications, privacy, pointer, UI and printing.

use super::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IdleTimings {
    pub dim: Option<u32>,
    pub lock: Option<u32>,
    pub screen_off: Option<u32>,
    pub suspend_battery: Option<u32>,
    /// Suspend after this long idle while plugged in; `None` (the default) never does.
    pub suspend_ac: Option<u32>,
    pub locked_screen_off: u32,
    pub media_blocks_lock: bool,
}

impl Default for IdleTimings {
    fn default() -> Self {
        Self {
            dim: Some(240),
            lock: Some(300),
            screen_off: Some(360),
            suspend_battery: Some(1200),
            suspend_ac: None,
            locked_screen_off: 30,
            media_blocks_lock: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotifBackend {
    #[default]
    Auto,
    Notifi,
    Builtin,
    Swaync,
    Mako,
    Dunst,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NotifSettings {
    pub backend: NotifBackend,
    pub show_summary: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacySettings {
    pub public_ip_lookup: bool,
    pub record_launches: bool,
    /// The bar shows what uses the microphone, a camera or a shared screen.
    pub indicator: bool,
    /// look=see>do_ converts money: the bridge asks the European Central Bank for its rates, at
    /// most once a day and only when an amount of money is typed.
    pub currency_rates: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            public_ip_lookup: true,
            record_launches: true,
            indicator: true,
            currency_rates: false,
        }
    }
}

/// libinput's pointer acceleration profile; `Default` leaves the device's own choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccelProfile {
    #[default]
    Default,
    Adaptive,
    Flat,
}

/// Pointer settings for mice, rendered into the `input` block of `generated.lua`.
/// Person-wide interface preferences (`[ui]`), not tied to a theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    /// Reduce motion: the shell skips its fades and crossfades and Hyprland's animations are
    /// off (generated.lua). Default false.
    pub reduce_motion: bool,
    /// What the Print key does (`uq-screenshot print` reads it from `state.toml`).
    pub print_action: PrintAction,
    /// Settings, and the settings windows of uQ's apps (through `tokens.json`), mark every
    /// setting that isn't at its default. Default true.
    pub highlight_changed: bool,
    /// How wide scroll bars are, everywhere uQ draws or styles them. Default thin.
    pub scrollbar_width: ScrollbarWidth,
    /// Scroll bars fade out while nothing scrolls. Default false: they always show when there
    /// is more than fits.
    pub scrollbar_autohide: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            reduce_motion: false,
            print_action: PrintAction::default(),
            highlight_changed: true,
            scrollbar_width: ScrollbarWidth::default(),
            scrollbar_autohide: false,
        }
    }
}

impl UiSettings {
    /// Set one `ui.*` key; false for a key that isn't one of these.
    pub(super) fn apply(&mut self, key: &str, value: &Value) -> Result<bool, SettingError> {
        let one_of = |choices: &str| invalid(key, format!("expected {choices}"));
        match key {
            "ui.reduce_motion" => self.reduce_motion = as_bool(key, value)?,
            "ui.highlight_changed" => self.highlight_changed = as_bool(key, value)?,
            "ui.scrollbar_autohide" => self.scrollbar_autohide = as_bool(key, value)?,
            "ui.scrollbar_width" => {
                self.scrollbar_width = ScrollbarWidth::deserialize(value)
                    .map_err(|_| one_of("thin, medium or wide"))?;
            }
            "ui.print_action" => {
                self.print_action = PrintAction::deserialize(value)
                    .map_err(|_| one_of("region, screen or window"))?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// How wide a scroll bar's handle is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScrollbarWidth {
    #[default]
    Thin,
    Medium,
    Wide,
}

impl ScrollbarWidth {
    /// The handle's width in pixels (the bar has 2 px of room on each side of it).
    pub fn px(self) -> u32 {
        match self {
            ScrollbarWidth::Thin => 4,
            ScrollbarWidth::Medium => 7,
            ScrollbarWidth::Wide => 11,
        }
    }
}

/// What Print takes a screenshot of. Ctrl+Print, Super+Print and Shift+Print (recording) keep
/// their own jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrintAction {
    /// Pick an area.
    #[default]
    Region,
    /// The screen under the pointer.
    Screen,
    /// The focused window.
    Window,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MouseSettings {
    /// -1.0 (slowest) to 1.0 (fastest); 0 is unchanged.
    pub sensitivity: f64,
    pub accel_profile: AccelProfile,
    pub natural_scroll: bool,
    pub left_handed: bool,
    /// Wheel scroll multiplier, 0.1 to 10.
    pub scroll_factor: f64,
}

impl Default for MouseSettings {
    fn default() -> Self {
        Self {
            sensitivity: 0.0,
            accel_profile: AccelProfile::Default,
            natural_scroll: false,
            left_handed: false,
            scroll_factor: 1.0,
        }
    }
}
