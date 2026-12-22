//! Which stored keys each settings row shows, by the row's `settingId`.

/// One row of a Settings page and the keys behind it. A key is `<section>.<path>` (`look.blur`,
/// `layouts.master.mfact`), a `SetSetting` key (`idle.dim`), or `theme`, `variant`, `schedule`.
pub struct Row {
    pub id: &'static str,
    pub keys: &'static [&'static str],
}

const fn row(id: &'static str, keys: &'static [&'static str]) -> Row {
    Row { id, keys }
}

/// Every row with a default to go back to. Left out on purpose: lists the person fills (window
/// rules, startup apps, app fixes, shortcuts, which mark their own), displays and wallpapers
/// (they belong to this computer, uQ has no default for them), and what other services keep
/// (the network, sound volumes, language). A page may mark such rows itself: see
/// `changedSettings` in docs/settings-pages.md.
pub const ROWS: &[Row] = &[
    // Appearance
    row("theme", &["theme"]),
    row("variant", &["variant"]),
    row("schedule", &["schedule"]),
    row("accent", &["appearance.accent"]),
    row("day-theme", &["appearance.day_theme"]),
    row("night-theme", &["appearance.night_theme"]),
    row("theme-apps", &["appearance.theme_apps"]),
    row("qt-style", &["appearance.qt_style"]),
    row("ui-font", &["appearance.ui_font"]),
    row("mono-font", &["appearance.mono_font"]),
    row("font-size", &["appearance.font_size"]),
    row("font-antialias", &["appearance.font_antialias"]),
    row("font-hinting", &["appearance.font_hinting"]),
    row("font-subpixel", &["appearance.font_subpixel"]),
    row("cursor-theme", &["appearance.cursor_theme"]),
    row("cursor-size", &["appearance.cursor_size"]),
    row("icon-theme", &["appearance.icon_theme"]),
    // Look and layouts
    row("gaps-inner", &["look.gaps_in"]),
    row("gaps-outer", &["look.gaps_out"]),
    row("border-width", &["look.border_width"]),
    row("rounding", &["look.rounding"]),
    row("scrollbar-width", &["ui.scrollbar_width"]),
    row("scrollbar-autohide", &["ui.scrollbar_autohide"]),
    row("blur", &["look.blur"]),
    row("blur-size", &["look.blur_size"]),
    row("blur-passes", &["look.blur_passes"]),
    row("shadow", &["look.shadow"]),
    row("animations", &["look.animations"]),
    row("animation-speed", &["look.animation_speed"]),
    row("window-animation", &["look.window_animation"]),
    row("workspace-animation", &["look.workspace_animation"]),
    row("bounce", &["look.bounce"]),
    row("dim-inactive", &["look.dim_inactive"]),
    row("dim-strength", &["look.dim_strength"]),
    row("wobble", &["look.wobble"]),
    row("reduce-motion", &["ui.reduce_motion"]),
    row("default-layout", &["layouts.default"]),
    row("workspace-layouts", &["layouts.workspaces"]),
    row(
        "dwindle-options",
        &[
            "layouts.dwindle.preserve_split",
            "layouts.dwindle.smart_split",
            "layouts.dwindle.force_split",
        ],
    ),
    row(
        "master-options",
        &[
            "layouts.master.mfact",
            "layouts.master.new_status",
            "layouts.master.orientation",
        ],
    ),
    row(
        "scrolling-options",
        &[
            "layouts.scrolling.column_width",
            "layouts.scrolling.fullscreen_on_one_column",
        ],
    ),
    // Accessibility
    row("screen-zoom", &["a11y.zoom"]),
    row("color-filter", &["a11y.color_filter"]),
    row("screen-keyboard", &["a11y.screen_keyboard"]),
    row("a11y-reduce-motion", &["ui.reduce_motion"]),
    // Displays › Night light
    row("night-light", &["night.enabled"]),
    row("night-warmth", &["night.temperature"]),
    row("night-schedule", &["night.schedule"]),
    row("night-from", &["night.from"]),
    row("night-to", &["night.to"]),
    row("brightness-linked", &["brightness.linked"]),
    // Apps and scaling
    row("sharp-x11", &["compat.sharp_x11"]),
    row("electron-wayland", &["compat.electron_wayland"]),
    row("chromium-wayland", &["compat.chromium_wayland"]),
    row("qt-wayland", &["compat.qt_wayland"]),
    row("steam-scale", &["compat.steam_scale"]),
    // Input
    row("keyboard-layouts", &["input.keyboard.layouts"]),
    row("layout-switch", &["input.keyboard.switch_combo"]),
    row("repeat-delay", &["input.keyboard.repeat_delay"]),
    row("repeat-rate", &["input.keyboard.repeat_rate"]),
    row("caps-lock", &["input.keyboard.caps_lock"]),
    row("compose-key", &["input.keyboard.compose_key"]),
    row("third-level", &["input.keyboard.third_level"]),
    row("numlock", &["input.keyboard.numlock"]),
    row("mouse-speed", &["mouse.sensitivity"]),
    row("mouse-accel", &["mouse.accel_profile"]),
    row("mouse-natural-scroll", &["mouse.natural_scroll"]),
    row("mouse-left-handed", &["mouse.left_handed"]),
    row("mouse-scroll-speed", &["mouse.scroll_factor"]),
    row("focus-follows-pointer", &["pointer.focus_follows"]),
    row("hide-pointer-typing", &["pointer.hide_while_typing"]),
    row("hide-pointer-idle", &["pointer.hide_after"]),
    row(
        "touchpad-natural-scroll",
        &["input.touchpad.natural_scroll"],
    ),
    row("tap-to-click", &["input.touchpad.tap_to_click"]),
    row("tap-and-drag", &["input.touchpad.tap_and_drag"]),
    row("drag-lock", &["input.touchpad.drag_lock"]),
    row("touchpad-right-click", &["input.touchpad.click_method"]),
    row(
        "touchpad-middle-click",
        &["input.touchpad.middle_emulation"],
    ),
    row("touchpad-scroll-method", &["input.touchpad.scroll_method"]),
    row("touchpad-scroll-speed", &["input.touchpad.scroll_factor"]),
    row(
        "disable-while-typing",
        &["input.touchpad.disable_while_typing"],
    ),
    row("device-overrides", &["input.devices"]),
    row("gestures", &["input.gestures"]),
    row("gesture-swipe-distance", &["input.swipe.distance"]),
    row("gesture-swipe-invert", &["input.swipe.invert"]),
    row("gesture-swipe-create", &["input.swipe.create_new"]),
    row("gesture-swipe-cancel", &["input.swipe.cancel_ratio"]),
    // Sound
    row("sound-events", &["sounds.enabled"]),
    row("sound-loudness", &["sounds.volume"]),
    row("sound-pack", &["sounds.pack"]),
    row("sound-what-plays", &["sounds.groups", "sounds.events"]),
    row("sound-clear-voice", &["sounds.clear_voice"]),
    // Bar and shell
    row("pins", &["pinned"]),
    row("providers", &["shell.providers"]),
    row(
        "islands",
        &["shell.bar.start", "shell.bar.center", "shell.bar.end"],
    ),
    row("edge-indicators", &["shell.edge_indicators"]),
    row("edge-style", &["shell.edge_style"]),
    row("edge-titles", &["shell.edge_titles"]),
    row("fit-windows", &["shell.fit_windows"]),
    row("close-buttons", &["shell.close_buttons"]),
    row("esc-close", &["shell.esc_close"]),
    row("window-pictures", &["shell.window_pictures"]),
    row("screen-corners", &["corners.top_left"]),
    row("corner-top-right", &["corners.top_right"]),
    row("corner-bottom-left", &["corners.bottom_left"]),
    row("corner-bottom-right", &["corners.bottom_right"]),
    row("lock-media", &["lockscreen.media"]),
    row("lock-battery", &["lockscreen.battery"]),
    row("lock-notifications", &["lockscreen.notifications"]),
    row("notif-backend", &["notif.backend"]),
    row("notif-summary", &["notif.show_summary"]),
    row("print-key", &["ui.print_action"]),
    row("idle-dim", &["idle.dim"]),
    row("idle-lock", &["idle.lock"]),
    row("idle-screen-off", &["idle.screen_off"]),
    row("idle-suspend", &["idle.suspend_battery"]),
    row("idle-suspend-ac", &["idle.suspend_ac"]),
    row("idle-locked-screen-off", &["idle.locked_screen_off"]),
    row("idle-media", &["idle.media_blocks_lock"]),
    // Startup
    row("start-stagger", &["autostart.stagger"]),
    row("start-retry", &["autostart.retry"]),
    row("start-restore", &["autostart.restore"]),
    // Privacy
    row("privacy-indicator", &["privacy.indicator"]),
    row("privacy-ip", &["privacy.public_ip_lookup"]),
    row("privacy-launches", &["privacy.record_launches"]),
    row("privacy-currency", &["privacy.currency_rates"]),
    // Date and time, Region, Default apps
    row("datetime-clock-24h", &["shell.clock_24h"]),
    row("datetime-date-format", &["shell.date_format"]),
    row("datetime-clock-style", &["shell.bar.options.clock.style"]),
    row("temp-unit", &["shell.temp_unit"]),
    row("default-terminal", &["shell.terminal"]),
];

pub fn find(id: &str) -> Option<&'static Row> {
    ROWS.iter().find(|r| r.id == id)
}
