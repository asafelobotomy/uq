//! Search entries for the Startup page.

use super::*;

pub(crate) static STARTUP_SETTINGS: [SearchEntry; 12] = [
    entry(
        "login-apps",
        "Apps that start when you log in",
        &["autostart", "login", "startup", "boot"],
    ),
    entry(
        "add-startup",
        "Add an app or command",
        &["autostart", "add", "command"],
    ),
    entry("start-delay", "Start delay", &["delay", "wait", "later"]),
    entry(
        "start-stagger",
        "Space out the starts",
        &["stagger", "gap", "one at a time", "order"],
    ),
    entry(
        "start-retry",
        "Try again if an app fails",
        &["retry", "again", "fail", "crash"],
    ),
    entry(
        "start-restore",
        "Restore your last session",
        &["restore", "session", "reopen", "resume", "workspace"],
    ),
    entry(
        "app-sets",
        "App sets",
        &["group", "open together", "workspace", "save apps", "launch"],
    ),
    entry(
        "logout-commands",
        "Commands at logout",
        &["logout", "log out", "shutdown", "script", "backup"],
    ),
    entry(
        "background-services",
        "Background services",
        &["service", "systemd", "daemon", "unit", "background"],
    ),
    entry(
        "services-show-all",
        "Show every service",
        &["service", "static", "all"],
    ),
    entry(
        "background-apps",
        "Apps allowed to run in the background",
        &["background", "flatpak", "permission", "portal", "tray"],
    ),
    entry(
        "env-vars",
        "Environment variables",
        &["env", "variable", "path", "export"],
    ),
];
