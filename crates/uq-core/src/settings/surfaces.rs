//! What the shell's own surfaces show and do, set key by key through [`Settings::apply`]: quick
//! settings (`quick.*`), the lock screen (`lockscreen.*`) and the screen corners (`corners.*`).
//! The shell and the lock read them; nothing is rendered from them.

use super::{SettingError, Settings, as_bool, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Quick settings' parts, by the names the shell gives them (`shell/logic/quickedit.js`), in the
/// order they come in when nobody moved them.
pub const QUICK_PARTS: [&str; 13] = [
    "sound",
    "soundapps",
    "network",
    "vpn",
    "bluetooth",
    "brightness",
    "night",
    "theme",
    "power",
    "session",
    "shutdown",
    "profile",
    "apps",
];

/// Quick settings as the person arranged them (`[quick]`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickPrefs {
    /// The parts that were moved, first to last within their tab; the others follow in uQ's order.
    pub order: Vec<String>,
    /// Parts not shown. A tab with none left isn't shown either.
    pub hidden: Vec<String>,
}

/// What the lock screen shows besides the time and the password field (`[lockscreen]`). Anyone
/// who sees the locked computer sees these, so each one is off until it is turned on.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LockScreen {
    /// What is playing, with previous, play or pause, and next.
    pub media: bool,
    pub battery: bool,
    /// How many notifications each app has sent since the lock. Never what they say.
    pub notifications: bool,
}

/// What pushing the pointer into a corner of the screen does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CornerAction {
    #[default]
    None,
    Overview,
    Desktop,
    Appmenu,
    Lookseedo,
    Notifications,
    Quicksettings,
    Lock,
    Screenoff,
}

impl CornerAction {
    pub const NAMES: &str = "none, overview, desktop, appmenu, lookseedo, notifications, quicksettings, lock or screenoff";
}

/// The screen's corners (`[corners]`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Corners {
    pub top_left: CornerAction,
    pub top_right: CornerAction,
    pub bottom_left: CornerAction,
    pub bottom_right: CornerAction,
}

/// The keys of these groups, in [`super::SETTING_KEYS`] order.
pub const SURFACE_KEYS: [&str; 9] = [
    "quick.order",
    "quick.hidden",
    "lockscreen.media",
    "lockscreen.battery",
    "lockscreen.notifications",
    "corners.top_left",
    "corners.top_right",
    "corners.bottom_left",
    "corners.bottom_right",
];

/// Quick settings' parts, each once.
fn as_parts(key: &str, v: &Value) -> Result<Vec<String>, SettingError> {
    let list = v
        .as_array()
        .ok_or_else(|| invalid(key, "expected a list of parts"))?;
    let mut out: Vec<String> = Vec::new();
    for item in list {
        let id = item
            .as_str()
            .filter(|s| QUICK_PARTS.contains(s))
            .ok_or_else(|| invalid(key, format!("unknown part {item}")))?;
        if !out.iter().any(|o| o == id) {
            out.push(id.to_string());
        }
    }
    Ok(out)
}

fn as_corner(key: &str, v: &Value) -> Result<CornerAction, SettingError> {
    serde_json::from_value(v.clone())
        .map_err(|_| invalid(key, format!("expected {}", CornerAction::NAMES)))
}

impl Settings {
    /// [`Settings::apply`] for the keys of this file. `Ok(false)` means the key isn't one.
    pub(super) fn apply_surface(&mut self, key: &str, value: &Value) -> Result<bool, SettingError> {
        match key {
            "quick.order" => self.quick.order = as_parts(key, value)?,
            "quick.hidden" => self.quick.hidden = as_parts(key, value)?,
            "lockscreen.media" => self.lockscreen.media = as_bool(key, value)?,
            "lockscreen.battery" => self.lockscreen.battery = as_bool(key, value)?,
            "lockscreen.notifications" => self.lockscreen.notifications = as_bool(key, value)?,
            "corners.top_left" => self.corners.top_left = as_corner(key, value)?,
            "corners.top_right" => self.corners.top_right = as_corner(key, value)?,
            "corners.bottom_left" => self.corners.bottom_left = as_corner(key, value)?,
            "corners.bottom_right" => self.corners.bottom_right = as_corner(key, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn everything_is_off_and_in_uqs_order_to_start_with() {
        let s = Settings::default();
        assert_eq!(s.quick, QuickPrefs::default());
        assert_eq!(s.lockscreen, LockScreen::default());
        assert_eq!(s.corners.top_left, CornerAction::None);
    }

    #[test]
    fn parts_are_known_and_listed_once() {
        let mut s = Settings::default();
        s.apply("quick.order", json!(["night", "theme", "night"]))
            .unwrap();
        assert_eq!(s.quick.order, ["night", "theme"]);
        s.apply("quick.hidden", json!(["vpn"])).unwrap();
        assert!(s.apply("quick.hidden", json!(["rm -rf"])).is_err());
        assert!(s.apply("quick.order", json!("night")).is_err());
        assert_eq!(s.quick.hidden, ["vpn"]);
    }

    #[test]
    fn corners_take_named_actions_only() {
        let mut s = Settings::default();
        s.apply("corners.bottom_right", json!("overview")).unwrap();
        assert_eq!(s.corners.bottom_right, CornerAction::Overview);
        assert!(s.apply("corners.bottom_right", json!("reboot")).is_err());
        assert!(s.apply("corners.middle", json!("lock")).is_err());
    }

    #[test]
    fn a_bad_value_in_the_file_costs_only_itself() {
        let s: Settings = serde_json::from_value(json!({
            "corners": {"top_left": "lock", "top_right": "nonsense"},
            "lockscreen": {"media": true, "battery": 3},
            "quick": {"hidden": ["vpn"], "order": ["nonsense"]},
        }))
        .unwrap();
        let (s, _) = s.validated();
        assert_eq!(s.corners.top_left, CornerAction::Lock);
        assert_eq!(s.corners.top_right, CornerAction::None);
        assert!(s.lockscreen.media && !s.lockscreen.battery);
        assert_eq!(s.quick.hidden, ["vpn"]);
        assert!(s.quick.order.is_empty());
    }
}
