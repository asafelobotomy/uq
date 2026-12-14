//! "Save my look as a theme" (Appearance › Import and export): the theme in use, both
//! variants, with the person's fonts, cursor, icons, corners and accent baked in, as a new
//! theme of their own. The window look (gaps, borders, effects) rides along as the file's
//! `[look]`, as an export with the look does.

use super::uqtheme::UqTheme;
use super::{Color, Theme, user};
use crate::settings::Appearance;

/// What to bake in besides the `appearance` overrides.
#[derive(Debug, Clone, Default)]
pub struct Extras {
    /// The accent in use instead of the theme's (a picked one, or the wallpaper's).
    pub accent: Option<Color>,
    /// The corner rounding set on the Look page.
    pub rounding: Option<u8>,
}

fn bake(t: &Theme, a: &Appearance, x: &Extras) -> Theme {
    let mut t = t.with_appearance(a);
    if let Some(r) = x.rounding {
        t.ui.radius = r;
    }
    match x.accent {
        Some(c) => t.with_accent(c),
        None => t,
    }
}

/// `base` (the theme in use, exported with its look) made into a new theme called `name`, whose
/// slug is free in `taken` (the user's theme ids, with or without `user-`). `None` when `name`
/// can't be a theme's name.
pub fn my_look(
    base: &UqTheme,
    a: &Appearance,
    x: &Extras,
    name: &str,
    taken: &[String],
) -> Option<UqTheme> {
    let name = name.trim();
    if !user::valid_display_text(name) {
        return None;
    }
    let taken: Vec<String> = taken
        .iter()
        .map(|id| id.strip_prefix(user::PREFIX).unwrap_or(id).to_string())
        .collect();
    let slug = user::slug_for(name, &taken);
    let id = format!("{}{slug}", user::PREFIX);
    let named = |t: Theme| Theme {
        id: id.clone(),
        name: name.to_string(),
        ..t
    };
    Some(UqTheme {
        slug,
        name: name.to_string(),
        author: None,
        dark: named(bake(&base.dark, a, x)),
        light: named(bake(&base.light, a, x)),
        look: base.look.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Variant;
    use crate::theme::tests::FIXTURE;
    use crate::theme::uqtheme::from_pair;

    fn base() -> UqTheme {
        let dark = Theme::from_toml(FIXTURE, "gruvbox", Variant::Dark).unwrap();
        let light = Theme::from_toml(FIXTURE, "gruvbox", Variant::Light).unwrap();
        from_pair(&dark, &light, None, None)
    }

    #[test]
    fn bakes_in_fonts_corners_and_accent() {
        let a = Appearance {
            ui_font: Some("Noto Sans".into()),
            icon_theme: Some("Papirus-Dark".into()),
            ..Appearance::default()
        };
        let x = Extras {
            accent: Some(Color([0x35, 0x84, 0xe4])),
            rounding: Some(4),
        };
        let t = my_look(&base(), &a, &x, "  Ocean at night ", &[]).unwrap();
        assert_eq!(
            (t.slug.as_str(), t.name.as_str()),
            ("ocean-at-night", "Ocean at night")
        );
        for v in [&t.dark, &t.light] {
            assert_eq!(v.id, "user-ocean-at-night");
            assert_eq!(v.name, "Ocean at night");
            assert_eq!(v.fonts.ui, "Noto Sans");
            assert_eq!(v.icons.theme, "Papirus-Dark");
            assert_eq!(v.ui.radius, 4);
            assert_eq!(v.colors.accent, Color([0x35, 0x84, 0xe4]));
        }
    }

    #[test]
    fn a_taken_name_gets_a_number_and_a_bad_one_is_refused() {
        let x = Extras::default();
        let a = Appearance::default();
        let taken = ["user-mine".to_string()];
        let t = my_look(&base(), &a, &x, "Mine", &taken).unwrap();
        assert_eq!(t.slug, "mine-2");
        assert!(my_look(&base(), &a, &x, "   ", &[]).is_none());
        assert!(my_look(&base(), &a, &x, &"x".repeat(65), &[]).is_none());
    }
}
