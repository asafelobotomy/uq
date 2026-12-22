//! Typed zbus clients: uqd's `org.uq.Desktop1` and the Settings app's `org.uq.Settings1`.
//! The signatures mirror `crates/uqd/src/dbus.rs`.

use std::collections::HashMap;

#[zbus::proxy(
    interface = "org.uq.Desktop1",
    default_service = "org.uq.Desktop1",
    default_path = "/org/uq/Desktop1"
)]
pub trait Desktop {
    fn get_theme(&self) -> zbus::Result<(String, String)>;
    /// Every write's last argument is its origin: `settings`, `uqctl`, `shell`, … ("" is unknown).
    fn set_theme(&self, name: &str, variant: &str, origin: &str) -> zbus::Result<()>;
    fn list_themes(&self) -> zbus::Result<Vec<String>>;
    /// JSON `{themes: [{id, name, author, user, missing, active}], skipped, root_is_link}`.
    fn list_theme_info(&self) -> zbus::Result<String>;
    /// A theme as `.uqtheme` text; with `with_look`, also the current window look.
    fn export_theme(&self, id: &str, with_look: bool) -> zbus::Result<String>;
    /// Add a theme from `.uqtheme` text; returns its id. `Conflict` if it exists and `replace`
    /// is false. It is not switched to.
    fn import_theme(
        &self,
        text: &str,
        replace: bool,
        with_look: bool,
        origin: &str,
    ) -> zbus::Result<String>;
    /// Remove one of the user's themes; JSON `{switched, profiles}`.
    fn delete_theme(&self, id: &str, origin: &str) -> zbus::Result<String>;
    fn get_schedule(&self) -> zbus::Result<String>;
    fn set_schedule(&self, json: &str, origin: &str) -> zbus::Result<()>;
    fn get_settings(&self) -> zbus::Result<String>;
    fn get_section(&self, domain: &str) -> zbus::Result<String>;
    fn set_section(&self, domain: &str, json: &str, origin: &str) -> zbus::Result<()>;
    fn list_input_devices(&self) -> zbus::Result<String>;
    fn list_outputs(&self) -> zbus::Result<String>;
    /// JSON array of the open windows (see `rules::WindowInfo`); `[]` when Hyprland is down.
    fn list_windows(&self) -> zbus::Result<String>;
    /// The Keyboard shortcuts page's view as JSON (see `keybinds::list`).
    fn list_binds(&self) -> zbus::Result<String>;
    /// Pause every shortcut for up to 15 s while a new one is pressed; returns the token for
    /// `resume_shortcuts`. Fails plainly when Hyprland isn't answering.
    fn pause_shortcuts(&self) -> zbus::Result<String>;
    fn resume_shortcuts(&self, token: &str) -> zbus::Result<()>;
    /// Ask the shell to let the user click a window. Returns JSON `{status, window?}` with
    /// status `picked`, `none`, `cancelled`, `timeout`, `no_shell` or `unavailable`; a second
    /// call while one is pending is `Conflict`. Takes up to 20 s.
    fn pick_window(&self) -> zbus::Result<String>;
    /// The shell's answer for pick `token`: `shown`, `click` or `cancel`.
    fn pick_done(&self, token: &str, outcome: &str) -> zbus::Result<()>;
    fn apply_monitors(&self, json: &str) -> zbus::Result<String>;
    fn confirm_monitors(&self, token: &str, origin: &str) -> zbus::Result<()>;
    fn revert_monitors(&self, token: &str) -> zbus::Result<()>;
    /// Save the connected screens and their layout as an arrangement; returns its id.
    fn remember_monitors(&self, name: &str, origin: &str) -> zbus::Result<String>;
    fn set_setting(&self, key: &str, json: &str, origin: &str) -> zbus::Result<()>;
    fn get_launch_counts(&self) -> zbus::Result<HashMap<String, u32>>;
    fn clear_launch_counts(&self) -> zbus::Result<()>;
    /// `{done, version, current, pending}` as JSON.
    fn get_welcome(&self) -> zbus::Result<String>;
    fn set_welcome_done(&self, version: u32) -> zbus::Result<()>;
    fn reset_welcome(&self) -> zbus::Result<()>;
    fn get_layouts(&self) -> zbus::Result<HashMap<String, String>>;
    fn set_layout(&self, workspace: &str, layout: &str, origin: &str) -> zbus::Result<()>;
    /// JSON array of history entries, newest first.
    fn list_history(&self, limit: u32) -> zbus::Result<String>;
    /// Returns the id of the entry the undo recorded.
    fn undo(&self, entry_id: &str, force: bool) -> zbus::Result<String>;
    /// JSON array of restore points, newest first.
    fn list_restore_points(&self) -> zbus::Result<String>;
    fn save_restore_point(&self, name: &str) -> zbus::Result<String>;
    fn delete_restore_point(&self, id: &str) -> zbus::Result<()>;
    fn restore(&self, id: &str) -> zbus::Result<()>;
    /// Every setting back to uQ's defaults (a restore point of the current ones first).
    fn reset_all(&self) -> zbus::Result<()>;
    /// The current settings as a backup file's text.
    fn export_settings(&self) -> zbus::Result<String>;
    fn import_settings(&self, text: &str) -> zbus::Result<()>;
    /// JSON `{key: {source, live, stored, detail}}` for one section (see `settings::provenance`).
    fn explain(&self, domain: &str) -> zbus::Result<String>;
    /// Run the section's render path again; writes no history, then emits `SectionChanged`.
    fn reapply(&self, domain: &str) -> zbus::Result<()>;

    /// JSON array of profiles (`id`, `name`, `icon`, `keys`, `power`, `active`), by name.
    fn list_profiles(&self) -> zbus::Result<String>;
    /// The profile's file text.
    fn get_profile(&self, id: &str) -> zbus::Result<String>;
    /// Save a profile from its file text; returns its id. `Conflict` if it exists and `replace`
    /// is false.
    fn set_profile(&self, toml: &str, replace: bool) -> zbus::Result<String>;
    fn delete_profile(&self, id: &str) -> zbus::Result<()>;
    /// JSON report `{active, kept, notices}`.
    fn apply_profile(&self, id: &str) -> zbus::Result<String>;
    /// JSON report, with `active` empty.
    fn profile_off(&self) -> zbus::Result<String>;
    /// JSON array of the startup apps: `{id, name, icon, source, enabled, can_toggle, delay, minimize,
    /// status, hidden?, reason?, exit?, signal?, log?, argv?}`.
    fn list_autostart(&self) -> zbus::Result<String>;
    /// JSON `{rules, problems, missing}`: the window rules from apps, each with `enabled`.
    fn list_integration_rules(&self) -> zbus::Result<String>;
    /// Start a startup app now. Refused when it is off, running, or can't run here.
    fn run_autostart(&self, id: &str) -> zbus::Result<()>;
    /// Stop a startup app that is running.
    fn stop_autostart(&self, id: &str) -> zbus::Result<()>;
    /// App sets: `list`, or `save`, `open` or `remove` the one called `name`. JSON
    /// `[{name, apps: [{id, name, workspace}]}]`.
    fn app_sets(&self, what: &str, name: &str) -> zbus::Result<String>;
    /// The shell is up; uqd starts the startup apps once per login. Returns at once.
    fn shell_ready(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn section_changed(&self, domain: &str, json: &str) -> zbus::Result<()>;
    #[zbus(signal)]
    fn theme_changed(&self, name: &str, variant: &str, tokens_path: &str) -> zbus::Result<()>;
    #[zbus(signal)]
    fn settings_changed(&self, json: &str) -> zbus::Result<()>;
    #[zbus(signal)]
    fn history_changed(&self) -> zbus::Result<()>;
    #[zbus(signal)]
    fn monitors_changed(&self) -> zbus::Result<()>;
    /// A pick began; the shell shows its overlay and answers `PickDone(token, …)`.
    #[zbus(signal)]
    fn pick_requested(&self, token: &str) -> zbus::Result<()>;
    /// The active profile, or `""`; also sent when the list of profiles changes.
    #[zbus(signal)]
    fn profile_changed(&self, id: &str) -> zbus::Result<()>;
    /// A startup app's status changed; `ListAutostart` has the new list.
    #[zbus(signal)]
    fn autostart_changed(&self) -> zbus::Result<()>;
    /// The user's themes changed; `ListThemeInfo` has the new list.
    #[zbus(signal)]
    fn themes_changed(&self) -> zbus::Result<()>;
}

/// The Settings app's single-instance interface. An empty `page_id` means "just raise".
#[zbus::proxy(
    interface = "org.uq.Settings1",
    default_service = "org.uq.Settings1",
    default_path = "/org/uq/Settings1"
)]
pub trait SettingsApp {
    fn show_page(&self, page_id: &str, setting_id: &str) -> zbus::Result<()>;
}

/// uqd's bus name (the default service of [`DesktopProxy`]).
pub const DESKTOP_NAME: &str = crate::uq_consts::dbus::DESKTOP_NAME;
/// The Settings app's single-instance bus name (the default service of [`SettingsAppProxy`]).
pub const SETTINGS_NAME: &str = "org.uq.Settings1";
/// The object path the Settings app serves `org.uq.Settings1` at.
pub const SETTINGS_PATH: &str = "/org/uq/Settings1";

/// Whether a call failed because nobody owns the destination name.
pub fn no_owner(err: &zbus::Error) -> bool {
    const NAMES: [&str; 2] = [
        "org.freedesktop.DBus.Error.ServiceUnknown",
        "org.freedesktop.DBus.Error.NameHasNoOwner",
    ];
    match err {
        zbus::Error::MethodError(name, _, _) => NAMES.contains(&name.as_str()),
        zbus::Error::FDO(e) => matches!(
            **e,
            zbus::fdo::Error::ServiceUnknown(_) | zbus::fdo::Error::NameHasNoOwner(_)
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_proxies() {
        use zbus::proxy::Defaults;
        let name = |n: &Option<zbus::names::BusName<'static>>| n.as_ref().unwrap().to_string();
        assert_eq!(DESKTOP_NAME, name(DesktopProxy::DESTINATION));
        assert_eq!(SETTINGS_NAME, name(SettingsAppProxy::DESTINATION));
        let path = SettingsAppProxy::PATH.as_ref().unwrap();
        assert_eq!(SETTINGS_PATH, path.as_str());
    }
}
