//! Search entries for the Problems page.

use super::*;

pub(crate) static PROBLEMS_SETTINGS: [SearchEntry; 5] = [
    entry(
        "crashes",
        "Crash reports",
        &["crash", "crashed", "report", "bug", "copy report"],
    ),
    entry(
        "problems",
        "Warnings and errors",
        &[
            "error", "errors", "warning", "log", "journal", "debug", "code", "memory", "freeze",
            "froze", "sleep", "heat",
        ],
    ),
    entry(
        "stopped-services",
        "Stopped services",
        &[
            "service",
            "failed",
            "background",
            "restart",
            "stopped",
            "daemon",
        ],
    ),
    entry(
        "drive-health",
        "Drive health",
        &[
            "drive",
            "disk",
            "ssd",
            "smart",
            "failing",
            "bad sectors",
            "wear",
            "hard disk",
            "storage",
        ],
    ),
    entry(
        "duplicate-apps",
        "Apps installed more than once",
        &[
            "duplicate",
            "twice",
            "flatpak",
            "appimage",
            "aur",
            "snap",
            "same app",
        ],
    ),
];
