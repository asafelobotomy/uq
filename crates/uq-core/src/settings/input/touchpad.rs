//! Touchpad options (`input.touchpad`), rendered into Hyprland's `input.touchpad` table.

use super::scroll_ok;
use crate::settings::{SettingError, invalid, lenient, round2};
use serde::{Deserialize, Serialize};

/// What a press on the touchpad counts as (libinput's click method).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClickMethod {
    /// The bottom-right corner is the right button.
    Areas,
    /// Two fingers press for a right click, three for a middle click.
    Fingers,
}

/// How the touchpad scrolls (`input:scroll_method`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollMethod {
    TwoFinger,
    Edge,
    Off,
}

impl ScrollMethod {
    /// Hyprland's word for it.
    pub fn hypr(self) -> &'static str {
        match self {
            ScrollMethod::TwoFinger => "2fg",
            ScrollMethod::Edge => "edge",
            ScrollMethod::Off => "no_scroll",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchpadSettings {
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub natural_scroll: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub tap_to_click: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub disable_while_typing: Option<bool>,
    /// 0.1 to 10, rounded to 2 places.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub scroll_factor: Option<f64>,
    /// Tap, then touch again and move, to drag.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub tap_and_drag: Option<bool>,
    /// A tap-drag carries on when the finger lifts for a moment.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub drag_lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub click_method: Option<ClickMethod>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub scroll_method: Option<ScrollMethod>,
    /// Left and right pressed together make a middle click.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub middle_emulation: Option<bool>,
}

impl TouchpadSettings {
    pub const FIELDS: [&str; 9] = [
        "natural_scroll",
        "tap_to_click",
        "disable_while_typing",
        "scroll_factor",
        "tap_and_drag",
        "drag_lock",
        "click_method",
        "scroll_method",
        "middle_emulation",
    ];

    pub fn validate(&self) -> Result<(), SettingError> {
        if !scroll_ok(self.scroll_factor) {
            return Err(invalid(
                "input.touchpad",
                "scroll_factor must be between 0.1 and 10",
            ));
        }
        Ok(())
    }

    pub(super) fn normalised(mut self) -> Self {
        self.scroll_factor = self.scroll_factor.map(round2);
        self
    }
}
