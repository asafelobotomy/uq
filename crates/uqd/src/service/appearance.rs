//! Appearance choices uqd works out itself: the accent colour (the theme's, one picked, or the
//! wallpaper's), the themes light and dark mean, and how text is drawn in every app.

use super::*;
use uq_core::settings::{Accent, Appearance};
use uq_core::theme::{Color, Theme};

/// The most colours of a wallpaper's palette looked at.
const MAX_PALETTE: usize = 64;

impl Desktop {
    /// The theme `next` renders with: the stored theme, with the person's font, cursor and icon
    /// choices, uQ's icon pack for it, the corners set on the Look page and the chosen accent.
    pub(crate) fn resolved_theme(&self, next: &State) -> Result<Theme, DesktopError> {
        let theme = self
            .themes
            .get(&next.theme, next.variant)
            .ok_or_else(|| DesktopError::UnknownTheme(next.theme.clone()))?
            .clone();
        let a = &next.settings.appearance;
        let mut theme = theme
            .with_appearance(a)
            .follow_icons(&self.paths.startup.icon_dirs());
        // Windows' corners set on the Look page are every app's corners too: the shell, uQ's
        // apps (tokens.json), Qt (uQ's style) and GTK all draw with the radius Hyprland rounds to.
        if let Some(r) = next.settings.look.rounding {
            theme.ui.radius = r;
        }
        if let Some(c) = a.accent.color(next.wallpaper_accent) {
            theme = theme.with_accent(c);
        }
        Ok(theme)
    }

    /// The main colours of the wallpaper on the main screen (`#rrggbb`), as the shell reads
    /// them. The liveliest becomes the accent while "From wallpaper" is chosen; otherwise it is
    /// only kept, so choosing it later needs no new reading. Automatic: never journalled.
    pub async fn set_wallpaper_colors(&mut self, colors: &[String]) -> Result<(), DesktopError> {
        let palette: Vec<Color> = colors
            .iter()
            .take(MAX_PALETTE)
            .filter_map(|c| c.parse().ok())
            .collect();
        let picked = uq_core::theme::accent::pick(&palette);
        if picked == self.state.wallpaper_accent {
            return Ok(());
        }
        let mut next = self.state.clone();
        next.wallpaper_accent = picked;
        if next.settings.appearance.accent == Accent::Wallpaper {
            self.commit(next, Change::Theme, Origin::Schedule).await
        } else {
            self.persist(next, Origin::Schedule)
        }
    }

    /// The theme picked for `v` in `a` (day or night), when there is one and it is installed.
    pub(crate) fn paired_theme(&self, a: &Appearance, v: Variant) -> Option<String> {
        a.paired_theme(v)
            .filter(|id| self.themes.get(id, v).is_some())
            .map(str::to_string)
    }

    /// The theme a `SetTheme(id, v)` ends on: switching light/dark on the theme in use goes to
    /// the theme picked for that side, when there is one; any other pick is kept as asked.
    pub(crate) fn toggle_target(&self, id: &str, v: Variant) -> String {
        let flip = id == self.state.theme && v != self.state.variant;
        flip.then(|| self.paired_theme(&self.state.settings.appearance, v))
            .flatten()
            .unwrap_or_else(|| id.to_string())
    }

    /// After an `appearance` write: a newly picked day or night theme for the side in use is
    /// switched to at once.
    pub(crate) fn follow_new_pair(&self, next: &mut State) {
        let v = next.variant;
        let (old, new) = (
            self.state.settings.appearance.paired_theme(v),
            next.settings.appearance.paired_theme(v),
        );
        if old != new
            && let Some(id) = self.paired_theme(&next.settings.appearance, v)
        {
            next.theme = id;
        }
    }

    /// Scroll bars in GTK apps (Firefox too): GNOME's key says whether they hide while idle; how
    /// wide they are is in the theme's GTK files. Left alone with "Theme other apps" off.
    pub(crate) fn sync_scrollbars(&self) {
        let s = &self.state.settings;
        if !s.appearance.theme_apps {
            return;
        }
        let hide = s.ui.scrollbar_autohide.to_string();
        let iface = "org.gnome.desktop.interface";
        if let Err(e) = self.sys.set(iface, "overlay-scrolling", &hide) {
            tracing::warn!("[THEME-003] scroll bars in GTK apps: {e}");
        }
    }

    /// How text is drawn, in every app: uQ's fontconfig file, and GNOME's keys for GTK apps
    /// (KDE apps read it from kdeglobals, with the rest of the look).
    pub(crate) fn sync_text_drawing(&self) {
        let r = self.state.settings.appearance.font_rendering();
        if let Err(e) = uq_core::fontconfig::sync(&self.paths, r) {
            tracing::warn!("[THEME-003] text drawing for other apps: {e}");
        }
        let order = match r.subpixel {
            uq_core::settings::Subpixel::None => "rgb",
            s => s.name(),
        };
        for (key, value) in [
            ("font-antialiasing", r.gnome_antialias()),
            ("font-hinting", r.hinting.gnome()),
            ("font-rgba-order", order),
        ] {
            if let Err(e) = self.sys.set("org.gnome.desktop.interface", key, value) {
                tracing::warn!("[THEME-003] text drawing for GTK apps: {e}");
            }
        }
    }

    /// Writes the theme folder again when `next` changes only what its files carry (the highlight
    /// on changed settings, the scroll bars): Hyprland's config stays as it is, so nothing is
    /// verified or reloaded.
    pub(crate) fn write_theme_for_ui(&self, next: &State) -> Result<(), DesktopError> {
        let carried = |state: &State| {
            let ui = &state.settings.ui;
            (
                ui.highlight_changed,
                ui.scrollbar_width,
                ui.scrollbar_autohide,
            )
        };
        if carried(&self.state) == carried(next) {
            return Ok(());
        }
        let files = self.render_theme(&self.resolved_theme(next)?, next)?;
        atomic_replace_dir(&self.paths.theme_dir, &files).map_err(io_err("writing theme files"))
    }
}
