//! uQ's boot splash ("Framed"): the Plymouth picture shows one of uQ's own generated wallpapers
//! in a card on the theme's colours. uqd works out which (here) and asks uq-settings-helper to
//! write `/etc/uq/boot-splash.conf`; root's `uq-boot-splash` draws from that file and rebuilds
//! the initramfs. The splash can't follow a slideshow, so anything but a single uQ wallpaper
//! shows [`DEFAULT_STYLE`].

use std::path::Path;

use crate::settings::Wallpaper;

/// The file uq-settings-helper writes and `uq-boot-splash.path` watches.
pub const CONF: &str = "/etc/uq/boot-splash.conf";
/// uQ's generated wallpaper styles (art/uq_art/wall_styles.py), as the pack names its files.
pub const STYLES: [&str; 5] = ["orbit", "islands", "contour", "aurora", "weave"];
/// The style shown when the wallpaper isn't one of uQ's own.
pub const DEFAULT_STYLE: &str = "orbit";

/// The style of uQ wallpaper the desktop shows: the one for every screen (`*`), else the first
/// screen's. A picture from the pack's `uq/<theme>-<variant>/` (or `uq/{theme}/`) folder is
/// that style; anything else, a folder or a slideshow is [`DEFAULT_STYLE`].
pub fn style_of(w: &Wallpaper) -> &'static str {
    let entry = w.outputs.get("*").or_else(|| w.outputs.values().next());
    entry
        .and_then(|e| e.image.as_deref())
        .and_then(style_of_path)
        .unwrap_or(DEFAULT_STYLE)
}

fn style_of_path(p: &Path) -> Option<&'static str> {
    if p.extension()? != "jpg" {
        return None;
    }
    let folder = p.parent()?;
    let name = folder.file_name()?.to_str()?;
    let themed = name == crate::wallpaper_pack::THEME_TOKEN
        || name.ends_with("-dark")
        || name.ends_with("-light");
    if !themed || folder.parent()?.file_name()? != "uq" {
        return None;
    }
    let stem = p.file_stem()?.to_str()?;
    STYLES.into_iter().find(|s| *s == stem)
}

/// Whether `s` is a name `uq-boot-splash` accepts: lowercase letters, digits and dashes.
pub fn valid_name(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.bytes()
            .next()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The text of [`CONF`]. User themes aren't shipped to root, so they take Graphite in the same
/// variant (as the wallpaper pack does).
pub fn conf(theme_id: &str, variant: &str, style: &str) -> String {
    let theme = if valid_name(theme_id) {
        theme_id
    } else {
        "graphite"
    };
    let variant = if variant == "light" { "light" } else { "dark" };
    let style = if STYLES.contains(&style) {
        style
    } else {
        DEFAULT_STYLE
    };
    format!(
        "# uQ's boot splash: written by uq-settings-helper when your theme or uQ wallpaper\n\
         # changes; uq-boot-splash draws from it.\ntheme={theme}\nvariant={variant}\nstyle={style}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::WallpaperEntry;

    fn with_image(output: &str, p: &str) -> Wallpaper {
        let mut w = Wallpaper::default();
        let e = WallpaperEntry {
            image: Some(p.into()),
            ..WallpaperEntry::default()
        };
        w.outputs.insert(output.into(), e);
        w
    }

    #[test]
    fn a_uq_wallpaper_gives_its_style() {
        let w = with_image("*", "/usr/share/uq/wallpapers/uq/{theme}/contour.jpg");
        assert_eq!(style_of(&w), "contour");
        let w = with_image(
            "DP-1",
            "/usr/share/uq/wallpapers/uq/rosewood-dark/weave.jpg",
        );
        assert_eq!(style_of(&w), "weave");
    }

    #[test]
    fn anything_else_gives_orbit() {
        assert_eq!(style_of(&Wallpaper::default()), "orbit");
        for p in [
            "/usr/share/uq/wallpapers/all/gifford-home-wilderness.jpg",
            "/usr/share/uq/wallpapers/uq/rosewood-dark/other.jpg",
            "/usr/share/uq/wallpapers/uq/rosewood/weave.jpg",
            "/usr/share/uq/wallpapers/uq/rosewood-dark/weave.png",
        ] {
            assert_eq!(style_of(&with_image("*", p)), "orbit", "{p}");
        }
        let mut w = Wallpaper::default();
        w.outputs.insert("*".into(), WallpaperEntry::default());
        assert_eq!(style_of(&w), "orbit");
    }

    #[test]
    fn conf_names_only_safe_values() {
        let c = conf("rosewood", "dark", "contour");
        assert!(
            c.ends_with("theme=rosewood\nvariant=dark\nstyle=contour\n"),
            "{c}"
        );
        let c = conf("user:Mine", "light", "../x");
        assert!(
            c.ends_with("theme=graphite\nvariant=light\nstyle=orbit\n"),
            "{c}"
        );
        assert!(!valid_name("") && !valid_name("-a") && !valid_name("A") && valid_name("a-1"));
    }
}
