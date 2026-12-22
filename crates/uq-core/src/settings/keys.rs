//! The setting keys and whole-section domains uqd accepts, and which of them change the rendered
//! config.

/// Every key `Settings::apply` accepts; anything else is rejected.
pub const SETTING_KEYS: [&str; 54] = [
    "pinned",
    "weather_location",
    "idle.dim",
    "idle.lock",
    "idle.screen_off",
    "idle.suspend_battery",
    "idle.suspend_ac",
    "idle.locked_screen_off",
    "idle.media_blocks_lock",
    "notif.backend",
    "notif.show_summary",
    "privacy.public_ip_lookup",
    "privacy.record_launches",
    "privacy.indicator",
    "privacy.currency_rates",
    "mouse.sensitivity",
    "mouse.accel_profile",
    "mouse.natural_scroll",
    "mouse.left_handed",
    "mouse.scroll_factor",
    "ui.reduce_motion",
    "ui.print_action",
    "ui.highlight_changed",
    "ui.scrollbar_width",
    "ui.scrollbar_autohide",
    "shell.clock_24h",
    "night.enabled",
    "night.temperature",
    "night.schedule",
    "night.from",
    "night.to",
    "a11y.zoom",
    "a11y.color_filter",
    "a11y.screen_keyboard",
    "pointer.focus_follows",
    "pointer.hide_while_typing",
    "pointer.hide_after",
    "brightness.screens",
    "brightness.linked",
    "sounds.enabled",
    "sounds.pack",
    "sounds.volume",
    "sounds.clear_voice",
    "sounds.groups",
    "sounds.events",
    "quick.order",
    "quick.hidden",
    "lockscreen.media",
    "lockscreen.battery",
    "lockscreen.notifications",
    "corners.top_left",
    "corners.top_right",
    "corners.bottom_left",
    "corners.bottom_right",
];

/// Keys that change Hyprland's config: uqd renders, verifies and reloads for these instead of
/// taking the light commit path. `ui.reduce_motion` turns Hyprland's animations off; the
/// night light (`night.*`) is hyprsunset's, not Hyprland's config. `ui.highlight_changed` and
/// `ui.scrollbar_*` are only in the theme folder's files, which uqd writes by themselves for them.
pub fn renders_config(key: &str) -> bool {
    key.starts_with("mouse.")
        || (key.starts_with("a11y.") && key != "a11y.screen_keyboard")
        || key.starts_with("pointer.")
        || key == "ui.reduce_motion"
}

/// Whole-section domains handled by [`Settings::section`](super::Settings::section) / [`Settings::set_section`](super::Settings::set_section).
pub const SECTION_DOMAINS: [&str; 14] = [
    "appearance",
    "wallpaper",
    "look",
    "layouts",
    "shell",
    "monitors",
    "input",
    "rules",
    "env",
    "compat",
    "autostart",
    "keybinds",
    "integration_rules",
    "auto_profiles",
];

/// Sections that change rendered config (theme env, Qt style, cursor, Hyprland look and
/// layouts, input): uqd re-renders for these. `monitors` is not one: uqd applies it through
/// `ApplyMonitors`, with a revert window, and refuses `SetSection("monitors")`. Nor is
/// `autostart`: uqd's file sync and runner read it, and nothing is rendered; the same goes for
/// `auto_profiles`, which uqd's watcher reads.
pub fn renders_section(domain: &str) -> bool {
    matches!(
        domain,
        "appearance"
            | "look"
            | "layouts"
            | "input"
            | "rules"
            | "env"
            | "compat"
            | "keybinds"
            | "integration_rules"
    )
}
