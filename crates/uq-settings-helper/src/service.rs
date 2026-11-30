//! The helper's operations and the `org.uq.SettingsHelper1` D-Bus interface.
//!
//! Every operation runs in the same order: check the arguments (closed sets, patterns, fd
//! type and size), then ask the [`Authority`], then write one fixed file under the write lock.
//! A refused or failed check writes nothing.

use crate::authority::{Action, Authority};
use crate::config::Config;
use crate::idle::Activity;
use crate::passwd::Passwd;
use crate::templates;
use crate::values::{GreeterVariant, Invalid, PowerAction, ThemeName, UID_MAX, UID_MIN, UserName};
use crate::write::{remove, write_atomic};
use crate::{NAME, PATH};
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use uq_core::settings::Monitors;
mod files;
pub use files::*;

/// The largest wallpaper copied (Phase 5 §4.1).
pub const MAX_WALLPAPER: u64 = 20 * 1024 * 1024;
/// How long reading the passed wallpaper fd may take before the call gives up.
pub const WALLPAPER_READ_TIMEOUT: Duration = Duration::from_secs(20);
/// The largest monitors JSON accepted (16 outputs fit in a few KiB).
pub const MAX_MONITORS_JSON: usize = 64 * 1024;
/// The largest `greetd.toml` the helper will read and rewrite.
pub const MAX_GREETD_TOML: u64 = 256 * 1024;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.uq.SettingsHelper1.Error")]
pub enum HelperError {
    #[zbus(error)]
    ZBus(zbus::Error),
    /// polkit refused, the prompt was cancelled, or the check could not be made.
    NotAuthorized(String),
    /// An argument was outside its closed set or pattern, or the fd was not acceptable.
    InvalidArgument(String),
    /// The write itself failed (the message says which fixed file).
    Failed(String),
}

impl From<Invalid> for HelperError {
    fn from(e: Invalid) -> Self {
        Self::InvalidArgument(e.0)
    }
}

fn failed(what: &Path, e: io::Error) -> HelperError {
    HelperError::Failed(format!("couldn't write {}: {e}", what.display()))
}

/// The operations, independent of D-Bus: `sender` is the caller's unique bus name.
pub struct Helper {
    cfg: Config,
    authority: Arc<dyn Authority>,
    passwd: Arc<dyn Passwd>,
    lock: tokio::sync::Mutex<()>,
    activity: Arc<Activity>,
}

impl Helper {
    pub fn new(cfg: Config, authority: Arc<dyn Authority>, passwd: Arc<dyn Passwd>) -> Self {
        Self {
            cfg,
            authority,
            passwd,
            lock: tokio::sync::Mutex::new(()),
            activity: Arc::new(Activity::default()),
        }
    }

    pub fn activity(&self) -> &Arc<Activity> {
        &self.activity
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    async fn authorize(&self, sender: &str, action: Action) -> Result<(), HelperError> {
        match self.authority.check(sender, action).await {
            Ok(true) => {
                tracing::info!("{} allowed for {sender}", action.id());
                Ok(())
            }
            Ok(false) => {
                tracing::info!("{} refused for {sender}", action.id());
                Err(HelperError::NotAuthorized(format!(
                    "not authorised for {}",
                    action.id()
                )))
            }
            Err(e) => {
                tracing::warn!("[HELPER-002] {} for {sender}: {e}", action.id());
                Err(HelperError::NotAuthorized(format!(
                    "couldn't check authorisation for {}: {e}",
                    action.id()
                )))
            }
        }
    }

    async fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), HelperError> {
        let _g = self.lock.lock().await;
        write_atomic(path, bytes).map_err(|e| failed(path, e))
    }

    /// `SetLogindPowerActions`: `/etc/systemd/logind.conf.d/50-uq.conf`. logind is never
    /// restarted; the drop-in applies at its next reload.
    pub async fn set_logind_power_actions(
        &self,
        sender: &str,
        lid: &str,
        lid_on_ac: &str,
        power_key: &str,
    ) -> Result<(), HelperError> {
        let lid = PowerAction::parse("lid", lid)?;
        let lid_on_ac = PowerAction::parse("lid_on_ac", lid_on_ac)?;
        let power_key = PowerAction::parse("power_key", power_key)?;
        self.authorize(sender, Action::Power).await?;
        let body = templates::logind(lid, lid_on_ac, power_key);
        self.write(&self.cfg.logind_dropin(), body.as_bytes()).await
    }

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

    /// `SetGreeterWallpaper`: copy the passed file byte for byte to
    /// `/var/lib/uq-greeter/wallpaper`. The fd must be a regular file of at most 20 MiB; it is
    /// read with `pread` from offset 0 (the caller's offset is untouched) and never decoded.
    /// The fd was opened by the caller, so the helper can only read what the caller could.
    pub async fn set_greeter_wallpaper(
        &self,
        sender: &str,
        fd: OwnedFd,
    ) -> Result<(), HelperError> {
        let file = File::from(fd);
        check_wallpaper_fd(&file)?;
        self.authorize(sender, Action::Greeter).await?;
        // A caller-controlled file (FUSE, a slow network mount) may stall a read: read off the
        // async threads, with a deadline.
        let read = tokio::task::spawn_blocking(move || read_capped(&file, MAX_WALLPAPER));
        let bytes = match tokio::time::timeout(WALLPAPER_READ_TIMEOUT, read).await {
            Err(_) => {
                return Err(HelperError::InvalidArgument(
                    "reading the wallpaper took too long".into(),
                ));
            }
            Ok(Err(e)) => return Err(HelperError::Failed(format!("wallpaper read: {e}"))),
            Ok(Ok(r)) => r?,
        };
        self.write(&self.cfg.greeter_wallpaper(), &bytes).await
    }

    /// `ClearGreeterWallpaper`: remove `/var/lib/uq-greeter/wallpaper` (the greeter then uses
    /// the theme's background colour).
    pub async fn clear_greeter_wallpaper(&self, sender: &str) -> Result<(), HelperError> {
        self.authorize(sender, Action::Greeter).await?;
        let path = self.cfg.greeter_wallpaper();
        let _g = self.lock.lock().await;
        remove(&path).map_err(|e| failed(&path, e))
    }

    /// `SetGreeterMonitors`: `/etc/uq/greeter-monitors.toml`, from a `monitors` section as
    /// JSON (`{"outputs": {...}}`), validated strictly by `uq_core`.
    pub async fn set_greeter_monitors(&self, sender: &str, json: &str) -> Result<(), HelperError> {
        let monitors = parse_monitors(json)?;
        self.authorize(sender, Action::Greeter).await?;
        let body = templates::greeter_monitors(&monitors);
        self.write(&self.cfg.greeter_monitors(), body.as_bytes())
            .await
    }

    /// `ClearGreeterMonitors`: remove `/etc/uq/greeter-monitors.toml`, so the login screen uses
    /// Hyprland's automatic layout again.
    pub async fn clear_greeter_monitors(&self, sender: &str) -> Result<(), HelperError> {
        self.authorize(sender, Action::Greeter).await?;
        let path = self.cfg.greeter_monitors();
        let _g = self.lock.lock().await;
        remove(&path).map_err(|e| failed(&path, e))
    }

    /// `SetStartupBanner`: switch the boot and shutdown banner on (remove `/etc/uq/banner-off`)
    /// or off (create it). The banner units check that file, and package updates never touch it.
    pub async fn set_startup_banner(&self, sender: &str, on: bool) -> Result<(), HelperError> {
        self.authorize(sender, Action::Greeter).await?;
        let path = self.cfg.banner_off();
        if on {
            let _g = self.lock.lock().await;
            remove(&path).map_err(|e| failed(&path, e))
        } else {
            self.write(
                &path,
                b"# The uQ boot and shutdown banner is off (uQ Settings). Delete this file to turn it on.\n",
            )
            .await
        }
    }

    /// `SetAutoLogin`: set (or with `""`, remove) `[initial_session]` in `/etc/uq/greetd.toml`.
    /// The user must exist with a regular uid and must not be locked or expired; the command is
    /// always the uQ session.
    pub async fn set_auto_login(&self, sender: &str, user: &str) -> Result<(), HelperError> {
        let user = if user.is_empty() {
            None
        } else {
            Some(self.check_auto_login_user(user)?)
        };
        self.authorize(sender, Action::AutoLogin).await?;
        let path = self.cfg.greetd_toml();
        let _g = self.lock.lock().await;
        let existing = read_config(&path, MAX_GREETD_TOML)?;
        let body = templates::greetd_autologin(&existing, user.as_ref())
            .map_err(|e| HelperError::Failed(e.to_string()))?;
        write_atomic(&path, body.as_bytes()).map_err(|e| failed(&path, e))
    }

    fn check_auto_login_user(&self, user: &str) -> Result<UserName, HelperError> {
        let user = UserName::parse(user)?;
        let uid = self
            .passwd
            .uid_of(user.as_str())
            .map_err(|e| HelperError::Failed(format!("user lookup failed: {e}")))?
            .ok_or_else(|| HelperError::InvalidArgument("no such user".into()))?;
        if !(UID_MIN..=UID_MAX).contains(&uid) {
            return Err(HelperError::InvalidArgument(format!(
                "auto-login is only for regular accounts (uid {UID_MIN} to {UID_MAX})"
            )));
        }
        // A locked or expired account must not be logged in without a password.
        let shadow = self
            .passwd
            .shadow(user.as_str())
            .map_err(|e| HelperError::Failed(format!("account lookup failed: {e}")))?;
        if let Some(why) = shadow.and_then(|s| s.refusal(crate::passwd::today())) {
            return Err(HelperError::InvalidArgument(format!(
                "auto-login isn't possible: {why}"
            )));
        }
        Ok(user)
    }
}

/// The D-Bus face of [`Helper`].
pub struct HelperIface {
    helper: Arc<Helper>,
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

fn sender_of(header: &zbus::message::Header<'_>) -> Result<String, HelperError> {
    header
        .sender()
        .map(|s| s.to_string())
        .ok_or_else(|| HelperError::NotAuthorized("the call has no sender".into()))
}

#[zbus::interface(name = "org.uq.SettingsHelper1")]
impl HelperIface {
    async fn set_logind_power_actions(
        &self,
        lid: &str,
        lid_on_ac: &str,
        power_key: &str,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper
            .set_logind_power_actions(&sender, lid, lid_on_ac, power_key)
            .await
    }

    async fn set_greeter_appearance(
        &self,
        theme: &str,
        variant: &str,
        hide_users: bool,
        reduce_motion: bool,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper
            .set_greeter_appearance(&sender, theme, variant, hide_users, reduce_motion)
            .await
    }

    async fn sync_greeter_theme(
        &self,
        theme: &str,
        variant: &str,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper
            .sync_greeter_theme(&sender, theme, variant)
            .await
    }

    async fn sync_greeter_clock(
        &self,
        clock_24h: bool,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.sync_greeter_clock(&sender, clock_24h).await
    }

    async fn set_greeter_wallpaper(
        &self,
        fd: zbus::wire::OwnedFd,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper
            .set_greeter_wallpaper(&sender, OwnedFd::from(fd))
            .await
    }

    async fn clear_greeter_wallpaper(
        &self,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.clear_greeter_wallpaper(&sender).await
    }

    async fn set_greeter_monitors(
        &self,
        json: &str,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.set_greeter_monitors(&sender, json).await
    }

    async fn clear_greeter_monitors(
        &self,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.clear_greeter_monitors(&sender).await
    }

    async fn set_startup_banner(
        &self,
        on: bool,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.set_startup_banner(&sender, on).await
    }

    async fn set_auto_login(
        &self,
        user: &str,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), HelperError> {
        let _busy = self.helper.activity.begin();
        let sender = sender_of(&header)?;
        self.helper.set_auto_login(&sender, user).await
    }
}

/// Export the interface on `conn` and claim [`NAME`].
pub async fn serve(conn: &zbus::Connection, helper: Arc<Helper>) -> zbus::Result<()> {
    conn.object_server()
        .at(PATH, HelperIface { helper })
        .await?;
    conn.request_name(NAME).await?;
    Ok(())
}

#[cfg(test)]
mod tests;
