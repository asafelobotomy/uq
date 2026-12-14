//! `appearance.accent`: the theme's own accent, one taken from the wallpaper, or a colour of the
//! person's choosing. Written `"theme"`, `"wallpaper"` or `"#rrggbb"`.

use crate::theme::Color;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    /// The theme's own accent.
    #[default]
    Theme,
    /// The liveliest colour of the wallpaper on the main screen, which the shell reports
    /// (`SetWallpaperColors`); the theme's own until it has.
    Wallpaper,
    /// This colour, made readable on the theme's background.
    Custom(Color),
}

impl Accent {
    /// The colour to use instead of the theme's, if any; `wallpaper` is what the shell last
    /// reported.
    pub fn color(self, wallpaper: Option<Color>) -> Option<Color> {
        match self {
            Accent::Theme => None,
            Accent::Wallpaper => wallpaper,
            Accent::Custom(c) => Some(c),
        }
    }
}

impl Serialize for Accent {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Accent::Theme => s.serialize_str("theme"),
            Accent::Wallpaper => s.serialize_str("wallpaper"),
            Accent::Custom(c) => s.serialize_str(&c.hex()),
        }
    }
}

impl<'de> Deserialize<'de> for Accent {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        match s.as_str() {
            "theme" => Ok(Accent::Theme),
            "wallpaper" => Ok(Accent::Wallpaper),
            hex => hex.parse().map(Accent::Custom).map_err(|_| {
                serde::de::Error::custom(
                    "must be \"theme\", \"wallpaper\" or a colour like #3584e4",
                )
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_and_writes_the_three_forms() {
        for (v, a) in [
            (json!("theme"), Accent::Theme),
            (json!("wallpaper"), Accent::Wallpaper),
            (json!("#3584e4"), Accent::Custom(Color([0x35, 0x84, 0xe4]))),
        ] {
            assert_eq!(serde_json::from_value::<Accent>(v.clone()).unwrap(), a);
            assert_eq!(serde_json::to_value(a).unwrap(), v);
        }
        for bad in [json!("blue"), json!("#12345"), json!(3)] {
            assert!(serde_json::from_value::<Accent>(bad).is_err());
        }
    }

    #[test]
    fn colour_to_use() {
        let c = Color([1, 2, 3]);
        assert_eq!(Accent::Theme.color(Some(c)), None);
        assert_eq!(Accent::Wallpaper.color(Some(c)), Some(c));
        assert_eq!(Accent::Wallpaper.color(None), None);
        assert_eq!(Accent::Custom(c).color(None), Some(c));
    }
}
