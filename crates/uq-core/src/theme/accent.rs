//! An accent colour other than the theme's own (`appearance.accent`): one the person picked, or
//! the liveliest colour of their wallpaper. Either is first made readable on the theme.

use super::derive::{accent_text, mix};
use super::{Color, Theme};
use crate::contrast::{contrast_ratio, luminance};

/// The contrast an accent needs against the background: WCAG's 3:1 for controls and large text.
pub const MIN_CONTRAST: f64 = 3.0;

/// `c`, moved toward white on a dark background (toward black on a light one) by the smallest
/// step of 5% that gives it [`MIN_CONTRAST`] against `bg`.
pub fn fit(c: Color, bg: Color) -> Color {
    let target = if luminance(bg) < 0.5 {
        Color([255, 255, 255])
    } else {
        Color([0, 0, 0])
    };
    (0..=20)
        .map(|k| mix(c, target, f64::from(k) * 0.05))
        .find(|m| contrast_ratio(*m, bg) >= MIN_CONTRAST)
        .unwrap_or(target)
}

/// Saturation and value (HSV), each 0.0 to 1.0.
fn sat_val(c: Color) -> (f64, f64) {
    let [r, g, b] = c.0.map(f64::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let s = if max == 0.0 { 0.0 } else { (max - min) / max };
    (s, max / 255.0)
}

/// The colour of a wallpaper's palette that makes the best accent: the most colourful one that
/// is neither near grey nor near black. `None` for a grey or very dark picture, which keeps the
/// theme's accent.
pub fn pick(palette: &[Color]) -> Option<Color> {
    palette
        .iter()
        .copied()
        .map(|c| (c, sat_val(c)))
        .filter(|(_, (s, v))| *s >= 0.25 && *v >= 0.25)
        .max_by(|a, b| {
            let score = |(s, v): (f64, f64)| s * v.sqrt();
            score(a.1).total_cmp(&score(b.1))
        })
        .map(|(c, _)| c)
}

impl Theme {
    /// The theme with `c` as its accent, made readable on its background, and text on the
    /// accent that reads.
    pub fn with_accent(mut self, c: Color) -> Theme {
        let accent = fit(c, self.colors.bg);
        self.colors.accent_text = accent_text(self.colors.accent_text, accent);
        self.colors.accent = accent;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::AA;

    const DARK: Color = Color([0x1e, 0x1e, 0x2e]);
    const LIGHT: Color = Color([0xfa, 0xfa, 0xfa]);

    #[test]
    fn a_readable_accent_is_kept() {
        let blue = Color([0x35, 0x84, 0xe4]);
        assert_eq!(fit(blue, DARK), blue);
        assert_eq!(fit(blue, LIGHT), blue);
    }

    #[test]
    fn a_dim_accent_is_lightened_on_dark_and_darkened_on_light() {
        let navy = Color([0x10, 0x20, 0x60]);
        let on_dark = fit(navy, DARK);
        assert!(contrast_ratio(on_dark, DARK) >= MIN_CONTRAST);
        assert!(luminance(on_dark) > luminance(navy));
        let pale = Color([0xf0, 0xe0, 0x90]);
        let on_light = fit(pale, LIGHT);
        assert!(contrast_ratio(on_light, LIGHT) >= MIN_CONTRAST);
        assert!(luminance(on_light) < luminance(pale));
    }

    #[test]
    fn pick_takes_the_liveliest_and_skips_greys() {
        let grey = Color([0x80, 0x80, 0x80]);
        let black = Color([0x05, 0x02, 0x10]);
        let teal = Color([0x20, 0xa0, 0x90]);
        let dull = Color([0x70, 0x60, 0x50]);
        assert_eq!(pick(&[grey, dull, teal, black]), Some(teal));
        assert_eq!(pick(&[grey, black]), None);
        assert_eq!(pick(&[]), None);
    }

    #[test]
    fn text_on_the_new_accent_reads() {
        let t = Theme::from_toml(
            crate::theme::tests::FIXTURE,
            "fx",
            crate::theme::Variant::Dark,
        )
        .unwrap();
        for c in [Color([0xff, 0xee, 0x00]), Color([0x60, 0x10, 0x90])] {
            let out = t.clone().with_accent(c);
            assert!(contrast_ratio(out.colors.accent, out.colors.bg) >= MIN_CONTRAST);
            assert!(contrast_ratio(out.colors.accent_text, out.colors.accent) >= AA);
        }
    }
}
