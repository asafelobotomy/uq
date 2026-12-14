//! uQ's boot splash (`/etc/uq/boot-splash.conf`): which theme colours and uQ wallpaper style
//! root's `uq-boot-splash` draws the Plymouth picture from.

use super::*;

impl Helper {
    /// `SyncBootSplash`: the theme and variant must name a shipped pre-rendered variant (a user
    /// theme isn't one: uqd sends Graphite for it) and the style one of uQ's wallpaper styles.
    /// The same file is left untouched, so the splash isn't redrawn for nothing.
    pub async fn sync_boot_splash(
        &self,
        sender: &str,
        theme: &str,
        variant: &str,
        style: &str,
    ) -> Result<(), HelperError> {
        let theme = ThemeName::parse(theme)?;
        let variant = GreeterVariant::parse(variant)?;
        if !uq_core::boot_splash::STYLES.contains(&style) {
            return Err(HelperError::InvalidArgument(format!(
                "{style:?} isn't one of uQ's wallpaper styles"
            )));
        }
        let tokens = self.cfg.rendered_tokens(&theme, variant);
        if !std::fs::metadata(&tokens).is_ok_and(|m| m.is_file()) {
            return Err(HelperError::InvalidArgument(format!(
                "{}-{} isn't an installed theme variant",
                theme.as_str(),
                variant.as_str()
            )));
        }
        self.authorize(sender, Action::GreeterTheme).await?;
        let _g = self.lock.lock().await;
        let path = self.cfg.boot_splash();
        let body = uq_core::boot_splash::conf(theme.as_str(), variant.as_str(), style);
        if std::fs::read_to_string(&path).is_ok_and(|old| old == body) {
            return Ok(());
        }
        write_atomic(&path, body.as_bytes()).map_err(|e| failed(&path, e))
    }
}
