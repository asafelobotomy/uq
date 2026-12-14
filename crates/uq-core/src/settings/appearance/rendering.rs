//! How text is drawn: smoothing, hinting and sub-pixel order (`appearance.font_*`). uqd passes
//! them to fontconfig, KDE apps and GTK apps (`crate::fontconfig`).

use serde::{Deserialize, Serialize};

/// How hard letters are pulled onto the pixel grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hinting {
    None,
    #[default]
    Slight,
    Medium,
    Full,
}

impl Hinting {
    /// fontconfig's and KDE's name (`hintslight`).
    pub fn fc(self) -> &'static str {
        match self {
            Hinting::None => "hintnone",
            Hinting::Slight => "hintslight",
            Hinting::Medium => "hintmedium",
            Hinting::Full => "hintfull",
        }
    }
    /// GNOME's `font-hinting` value.
    pub fn gnome(self) -> &'static str {
        match self {
            Hinting::None => "none",
            Hinting::Slight => "slight",
            Hinting::Medium => "medium",
            Hinting::Full => "full",
        }
    }
}

/// The order of the screen's colour stripes, for sharper text on LCD screens; `None` draws
/// text in greys only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subpixel {
    #[default]
    None,
    Rgb,
    Bgr,
    Vrgb,
    Vbgr,
}

impl Subpixel {
    /// fontconfig's, KDE's and GNOME's name for the order.
    pub fn name(self) -> &'static str {
        match self {
            Subpixel::None => "none",
            Subpixel::Rgb => "rgb",
            Subpixel::Bgr => "bgr",
            Subpixel::Vrgb => "vrgb",
            Subpixel::Vbgr => "vbgr",
        }
    }
}

/// The three choices together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FontRendering {
    pub antialias: bool,
    pub hinting: Hinting,
    pub subpixel: Subpixel,
}

impl FontRendering {
    /// What every Arch system draws with when nobody says otherwise: smooth, slight, greys.
    pub const SYSTEM: FontRendering = FontRendering {
        antialias: true,
        hinting: Hinting::Slight,
        subpixel: Subpixel::None,
    };

    /// GNOME's `font-antialiasing`: `none`, `grayscale` or `rgba`.
    pub fn gnome_antialias(self) -> &'static str {
        match (self.antialias, self.subpixel) {
            (false, _) => "none",
            (true, Subpixel::None) => "grayscale",
            (true, _) => "rgba",
        }
    }
}
