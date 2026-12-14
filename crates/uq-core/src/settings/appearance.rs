//! The `appearance` section: font, cursor and icon overrides (`None` = use the theme).

use super::{SettingError, invalid};
use crate::qtstyle::QtStyle;
use serde::{Deserialize, Serialize};

mod accent;
mod rendering;
pub use accent::Accent;
pub use rendering::{FontRendering, Hinting, Subpixel};

const MAX_FONT_CHARS: usize = 100;

/// Unknown keys are ignored on load (a newer uqd's state.toml still loads) and rejected by
/// [`super::Settings::set_section`] via [`Appearance::FIELDS`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mono_font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_size: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_theme: Option<String>,
    /// The Qt Widgets style apps get (see [`QtStyle::resolve`]). The `kvantum` switch of older
    /// versions is dropped on load: everyone moves to uQ's style.
    pub qt_style: QtStyle,
    /// uQ keeps other apps' look in step with the theme (qt6ct, kdeglobals, GTK css,
    /// Flatpak): it writes its colours, fonts, icons and style into those files even when they
    /// were changed elsewhere (qt6ct's or KDE's settings app), keeping a copy first. Off leaves
    /// every app's own settings alone.
    pub theme_apps: bool,
    /// The accent colour: the theme's, the wallpaper's, or one picked.
    pub accent: Accent,
    /// The theme light means and the theme dark means, for the light/dark switch and the
    /// schedule; `None` keeps the theme in use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub night_theme: Option<String>,
    /// Smooth the edges of letters.
    pub font_antialias: bool,
    pub font_hinting: Hinting,
    pub font_subpixel: Subpixel,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            ui_font: None,
            mono_font: None,
            font_size: None,
            cursor_theme: None,
            cursor_size: None,
            icon_theme: None,
            qt_style: QtStyle::default(),
            theme_apps: true,
            accent: Accent::Theme,
            day_theme: None,
            night_theme: None,
            font_antialias: true,
            font_hinting: Hinting::default(),
            font_subpixel: Subpixel::default(),
        }
    }
}

fn font(key: &str, v: &Option<String>) -> Result<(), SettingError> {
    let Some(s) = v else { return Ok(()) };
    let n = s.chars().count();
    if !(1..=MAX_FONT_CHARS).contains(&n) {
        return Err(invalid(
            key,
            format!("must be 1 to {MAX_FONT_CHARS} characters"),
        ));
    }
    if s.chars().any(char::is_control) {
        return Err(invalid(key, "must not contain control characters"));
    }
    Ok(())
}

/// A cursor or icon theme name uqd accepts: `^[A-Za-z0-9._+ -]{1,64}$`, and not `.` or `..`.
pub fn valid_theme_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b' ' | b'-'))
        && s != "."
        && s != ".."
}

fn theme_name(key: &str, v: &Option<String>) -> Result<(), SettingError> {
    let Some(s) = v else { return Ok(()) };
    if valid_theme_name(s) {
        Ok(())
    } else {
        Err(invalid(
            key,
            "must match ^[A-Za-z0-9._+ -]{1,64}$ and not be . or ..",
        ))
    }
}

/// A theme id (`graphite`, `user-ocean`): lower-case letters, digits and `-`, 1 to 64.
fn theme_id(key: &str, v: &Option<String>) -> Result<(), SettingError> {
    let Some(s) = v else { return Ok(()) };
    let ok = (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(invalid(
            key,
            "must be a theme id like graphite or user-ocean",
        ))
    }
}

pub(super) fn ranged(key: &str, v: Option<u8>, lo: u8, hi: u8) -> Result<(), SettingError> {
    match v {
        Some(n) if !(lo..=hi).contains(&n) => {
            Err(invalid(key, format!("must be between {lo} and {hi}")))
        }
        _ => Ok(()),
    }
}

impl Appearance {
    /// Every key the API accepts.
    pub const FIELDS: [&str; 14] = [
        "ui_font",
        "mono_font",
        "font_size",
        "cursor_theme",
        "cursor_size",
        "icon_theme",
        "qt_style",
        "theme_apps",
        "accent",
        "day_theme",
        "night_theme",
        "font_antialias",
        "font_hinting",
        "font_subpixel",
    ];

    /// The theme that `variant` means, when one is picked for it.
    pub fn paired_theme(&self, variant: crate::theme::Variant) -> Option<&str> {
        match variant {
            crate::theme::Variant::Light => self.day_theme.as_deref(),
            crate::theme::Variant::Dark => self.night_theme.as_deref(),
        }
    }

    pub fn font_rendering(&self) -> FontRendering {
        FontRendering {
            antialias: self.font_antialias,
            hinting: self.font_hinting,
            subpixel: self.font_subpixel,
        }
    }

    pub fn validate(&self) -> Result<(), SettingError> {
        font("appearance.ui_font", &self.ui_font)?;
        font("appearance.mono_font", &self.mono_font)?;
        ranged("appearance.font_size", self.font_size, 6, 32)?;
        theme_name("appearance.cursor_theme", &self.cursor_theme)?;
        ranged("appearance.cursor_size", self.cursor_size, 16, 96)?;
        theme_name("appearance.icon_theme", &self.icon_theme)?;
        theme_id("appearance.day_theme", &self.day_theme)?;
        theme_id("appearance.night_theme", &self.night_theme)
    }
}

#[cfg(test)]
mod tests;
