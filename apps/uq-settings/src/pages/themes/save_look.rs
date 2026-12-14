//! "Save my look as a theme": the look in use becomes a theme of the person's own
//! ([`uq_core::theme::my_look`]), added through uqd's `ImportTheme` like every other theme.

use super::*;
use uq_core::settings::{Accent, Appearance};
use uq_core::theme::my_look::{Extras, my_look};

impl ThemesState {
    /// The names a new theme can't take: the user's theme ids, and the folders uQ skipped,
    /// which still hold their names on disk.
    pub(super) async fn taken(proxy: &DesktopProxy<'_>) -> zbus::Result<Vec<String>> {
        let info = Self::info(proxy).await?;
        let mut taken = Self::user_ids(proxy).await?;
        taken.extend(
            info["skipped"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s["folder"].as_str().map(str::to_string)),
        );
        Ok(taken)
    }

    pub(super) async fn save_look(
        &self,
        proxy: &DesktopProxy<'_>,
        name: &str,
        shown_accent: &str,
    ) -> zbus::Result<()> {
        let (id, _) = proxy.get_theme().await?;
        let base = uqtheme::parse(&proxy.export_theme(&id, true).await?)
            .map_err(|e| failure(e.to_string()))?;
        let a: Appearance =
            serde_json::from_value(parse_json(&proxy.get_section("appearance").await?)?)
                .map_err(|e| failure(format!("uQ's appearance settings didn't read: {e}")))?;
        let look = parse_json(&proxy.get_section("look").await?)?;
        let extras = Extras {
            accent: match a.accent {
                Accent::Theme => None,
                Accent::Custom(c) => Some(c),
                Accent::Wallpaper => shown_accent.parse().ok(),
            },
            rounding: look["rounding"].as_u64().and_then(|r| u8::try_from(r).ok()),
        };
        let taken = Self::taken(proxy).await?;
        let theme = my_look(&base, &a, &extras, name, &taken)
            .ok_or_else(|| failure("Give the theme a name of 1 to 64 letters."))?;
        // The window look in the file is the one in use already, so nothing more to write.
        let new_id = proxy
            .import_theme(&uqtheme::to_text(&theme), false, false, ORIGIN)
            .await?;
        let mut shown = self.shown.lock().unwrap();
        let seq = shown.next();
        shown.imported = Some(Imported {
            seq,
            id: new_id,
            name: theme.name,
            unused_look: false,
        });
        Ok(())
    }
}
