//! Search entries for the Devices and Connections pages.

use super::*;

pub(crate) static DISPLAYS_SETTINGS: [SearchEntry; 21] = [
    entry(
        "display-arrangement",
        "Display arrangement",
        &["monitor", "screen", "position", "layout", "left", "right"],
    ),
    entry(
        "display-resolution",
        "Resolution",
        &["monitor", "screen", "size", "pixels", "4k"],
    ),
    entry(
        "display-refresh",
        "Refresh rate",
        &["monitor", "screen", "hz", "frame rate", "144"],
    ),
    entry(
        "display-scale",
        "Display scale",
        &["monitor", "screen", "zoom", "hidpi", "bigger", "smaller"],
    ),
    entry(
        "display-rotation",
        "Rotation",
        &[
            "monitor",
            "screen",
            "portrait",
            "landscape",
            "rotate",
            "flip",
        ],
    ),
    entry(
        "display-enabled",
        "Use this display",
        &["monitor", "screen", "turn off", "disable", "on"],
    ),
    entry(
        "display-mirror",
        "Mirror a display",
        &[
            "monitor",
            "screen",
            "duplicate",
            "same picture",
            "projector",
        ],
    ),
    entry(
        "display-vrr",
        "Variable refresh rate",
        &[
            "monitor",
            "screen",
            "vrr",
            "freesync",
            "g-sync",
            "adaptive sync",
            "hz",
        ],
    ),
    entry(
        "display-main",
        "Main display",
        &["main", "primary", "notifications"],
    ),
    entry(
        "display-bar",
        "Show the bar on",
        &["bar", "panel", "screens"],
    ),
    entry(
        "display-arrangements-auto",
        "Switch arrangements when screens change",
        &["profile", "dock", "hotplug", "automatic"],
    ),
    entry(
        "display-remember",
        "Remember for these screens",
        &["save", "profile", "layout"],
    ),
    entry(
        "display-workspaces",
        "Workspaces across screens",
        &["workspace", "monitor", "planner"],
    ),
    entry(
        "display-workspaces-back",
        "Move workspaces back when a screen returns",
        &["workspace", "return", "dock"],
    ),
    entry(
        "night-light",
        "Night light",
        &[
            "blue light",
            "warm",
            "redshift",
            "night shift",
            "eye strain",
            "evening",
        ],
    ),
    entry(
        "night-warmth",
        "Night light warmth",
        &["colour temperature", "color temperature", "kelvin", "warm"],
    ),
    entry(
        "night-schedule",
        "When night light is on",
        &["sunset", "sunrise", "schedule", "hours", "all day"],
    ),
    entry(
        "night-from",
        "Night light turns on at",
        &["time", "evening", "start"],
    ),
    entry(
        "night-to",
        "Night light turns off at",
        &["time", "morning", "end"],
    ),
    entry(
        "monitor-brightness",
        "Brightness of desktop monitors",
        &["ddc", "ddcutil", "external", "dim", "backlight"],
    ),
    entry(
        "brightness-linked",
        "Same brightness on every screen",
        &["ddc", "external", "together", "sync"],
    ),
];

pub(crate) static SOUND_SETTINGS: [SearchEntry; 8] = [
    entry(
        "sound-output",
        "Play sound through",
        &[
            "speakers",
            "headphones",
            "volume",
            "mute",
            "output",
            "test sound",
        ],
    ),
    entry(
        "sound-input",
        "Record sound from",
        &["microphone", "mic", "input", "recording", "volume"],
    ),
    entry(
        "sound-clear-voice",
        "Clear voice",
        &[
            "noise",
            "background noise",
            "microphone",
            "suppression",
            "krisp",
        ],
    ),
    entry(
        "sound-apps",
        "App volume",
        &["app volume", "mixer", "per app", "playing"],
    ),
    entry(
        "sound-profiles",
        "Sound card modes",
        &["profile", "sound card", "hdmi", "duplex"],
    ),
    entry(
        "sound-events",
        "Event sounds",
        &[
            "alert",
            "beep",
            "notification sound",
            "system sounds",
            "volume",
            "mute",
        ],
    ),
    entry(
        "sound-loudness",
        "How loud event sounds are",
        &["volume", "quieter", "louder", "alert"],
    ),
    entry(
        "sound-pack",
        "Sound pack",
        &[
            "sound theme",
            "chime",
            "retro",
            "calm",
            "freedesktop",
            "silent",
        ],
    ),
    entry(
        "sound-what-plays",
        "Which events play a sound",
        &[
            "low battery",
            "screenshot",
            "login",
            "plug in",
            "error",
            "own sound file",
        ],
    ),
];

pub(crate) static BLUETOOTH_SETTINGS: [SearchEntry; 4] = [
    entry(
        "bluetooth-power",
        "Bluetooth",
        &["bluetooth", "wireless", "turn on", "turn off"],
    ),
    entry(
        "bluetooth-visible",
        "Let other devices find this computer",
        &["discoverable", "visible", "find", "bluetooth name"],
    ),
    entry(
        "bluetooth-devices",
        "Your Bluetooth devices",
        &[
            "paired",
            "headphones",
            "connect",
            "battery",
            "forget",
            "trust",
        ],
    ),
    entry(
        "bluetooth-pair",
        "Pair a new device",
        &["pair", "add device", "scan", "keyboard", "mouse", "speaker"],
    ),
];

pub(crate) static PRINTERS_SETTINGS: [SearchEntry; 4] = [
    entry(
        "printers-list",
        "Your printers",
        &[
            "printer",
            "printing",
            "default printer",
            "pause",
            "remove printer",
            "cups",
        ],
    ),
    entry(
        "printers-queue",
        "Documents waiting to print",
        &["print queue", "jobs", "cancel printing", "stuck"],
    ),
    entry(
        "printers-test",
        "Print a test page",
        &["test page", "check printer"],
    ),
    entry(
        "printers-add",
        "Add a printer",
        &[
            "add printer",
            "network printer",
            "usb printer",
            "driver",
            "scan",
            "pdf printer",
        ],
    ),
];

pub(crate) static NETWORK_SETTINGS: [SearchEntry; 8] = [
    entry(
        "wifi",
        "Wi-Fi",
        &["wireless", "wlan", "internet", "join", "password"],
    ),
    entry(
        "hidden-network",
        "Join a hidden network",
        &["hidden", "ssid", "not listed"],
    ),
    entry(
        "saved-connections",
        "Saved connections",
        &["forget", "known networks", "connect automatically"],
    ),
    entry("wired", "Wired network", &["ethernet", "cable", "lan"]),
    entry(
        "vpn",
        "VPN",
        &[
            "wireguard",
            "openvpn",
            "tunnel",
            "import",
            "private network",
        ],
    ),
    entry(
        "hotspot",
        "Hotspot",
        &["share connection", "tethering", "access point"],
    ),
    entry(
        "ip-settings",
        "Addresses and DNS",
        &["ip", "dns", "static", "manual address", "gateway", "ipv6"],
    ),
    entry(
        "metered",
        "Metered connection",
        &["data limit", "mobile data", "data plan"],
    ),
];
