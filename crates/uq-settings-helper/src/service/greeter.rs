//! The login screen's look (`/etc/uq/greeter.toml`): the theme, the two switches and the clock.

use super::*;

impl Helper {
    /// `SetGreeterAppearance`: `/etc/uq/greeter.toml`. The theme and variant must name a
    /// shipped pre-rendered variant.
    pub async fn set_greeter_appearance(
        &self,
        sender: &str,
        theme: &str,
        variant: &str,
        hide_users: bool,
        reduce_motion: bool,
    ) -> Result<(), HelperError> {
        let theme = ThemeName::parse(theme)?;
        let variant = GreeterVariant::parse(variant)?;
        let tokens = self.cfg.rendered_tokens(&theme, variant);
        if !std::fs::metadata(&tokens).is_ok_and(|m| m.is_file()) {
            return Err(HelperError::InvalidArgument(format!(
                "{}-{} isn't an installed theme variant",
                theme.as_str(),
                variant.as_str()
            )));
        }
        self.authorize(sender, Action::Greeter).await?;
        let _g = self.lock.lock().await;
        let path = self.cfg.greeter_toml();
        let clock = flag(&greeter_table(&path), "clock_24h", true);
        let body = templates::greeter(&theme, variant, hide_users, reduce_motion, clock);
        write_atomic(&path, body.as_bytes()).map_err(|e| failed(&path, e))
    }

    /// `SyncGreeterTheme`: the login screen's theme and variant only; `hide_users` and
    /// `reduce_motion` stay as they are in `/etc/uq/greeter.toml` (false when it is missing or
    /// unreadable). The theme and variant must name a shipped pre-rendered variant.
    pub async fn sync_greeter_theme(
        &self,
        sender: &str,
        theme: &str,
        variant: &str,
    ) -> Result<(), HelperError> {
        let theme = ThemeName::parse(theme)?;
        let variant = GreeterVariant::parse(variant)?;
        let tokens = self.cfg.rendered_tokens(&theme, variant);
        if !std::fs::metadata(&tokens).is_ok_and(|m| m.is_file()) {
            return Err(HelperError::InvalidArgument(format!(
                "{}-{} isn't an installed theme variant",
                theme.as_str(),
                variant.as_str()
            )));
        }
        self.authorize(sender, Action::GreeterTheme).await?;
        // Read and write under one hold of the write lock, so a Settings change to `hide_users`
        // or `reduce_motion` that lands in between is not overwritten with the old values.
        let _g = self.lock.lock().await;
        let path = self.cfg.greeter_toml();
        let t = greeter_table(&path);
        let body = templates::greeter(
            &theme,
            variant,
            flag(&t, "hide_users", false),
            flag(&t, "reduce_motion", false),
            flag(&t, "clock_24h", true),
        );
        write_atomic(&path, body.as_bytes()).map_err(|e| failed(&path, e))
    }

    /// `SyncGreeterClock`: the login screen's 12 or 24-hour clock only, so it shows the time
    /// the way the desktop's clock does. Everything else in `/etc/uq/greeter.toml` stays as it
    /// is; a file that is missing or names no shipped theme is left alone.
    pub async fn sync_greeter_clock(
        &self,
        sender: &str,
        clock_24h: bool,
    ) -> Result<(), HelperError> {
        self.authorize(sender, Action::GreeterTheme).await?;
        let _g = self.lock.lock().await;
        let path = self.cfg.greeter_toml();
        let t = greeter_table(&path);
        let text = |k: &str| {
            t.as_ref()
                .and_then(|t| t.get(k))
                .and_then(toml::Value::as_str)
        };
        let theme = ThemeName::parse(text("theme").unwrap_or_default())?;
        let variant = GreeterVariant::parse(text("variant").unwrap_or_default())?;
        let body = templates::greeter(
            &theme,
            variant,
            flag(&t, "hide_users", false),
            flag(&t, "reduce_motion", false),
            clock_24h,
        );
        write_atomic(&path, body.as_bytes()).map_err(|e| failed(&path, e))
    }
}

/// `/etc/uq/greeter.toml` as it is now; `None` when it is missing or unreadable.
fn greeter_table(path: &Path) -> Option<toml::Table> {
    std::fs::read_to_string(path).ok()?.parse().ok()
}

/// A switch of the current login-screen file, `default` when the file doesn't say.
fn flag(t: &Option<toml::Table>, key: &str, default: bool) -> bool {
    t.as_ref()
        .and_then(|t| t.get(key))
        .and_then(toml::Value::as_bool)
        .unwrap_or(default)
}
