//! Search entries for the Privacy page.

use super::*;

pub(crate) static PRIVACY_SETTINGS: [SearchEntry; 7] = [
    entry(
        "privacy-indicator",
        "Microphone, camera and screen in use",
        &[
            "privacy",
            "microphone",
            "mic",
            "camera",
            "webcam",
            "screen sharing",
            "indicator",
            "recording",
        ],
    ),
    entry(
        "privacy-ip",
        "Public IP lookup",
        &["privacy", "network", "online", "address"],
    ),
    entry(
        "privacy-currency",
        "Exchange rates",
        &[
            "privacy", "currency", "money", "convert", "euro", "dollar", "pound", "online",
        ],
    ),
    entry(
        "privacy-launches",
        "Remember launched apps",
        &["privacy", "history", "record", "frequency"],
    ),
    entry(
        "clear-launch-counts",
        "Clear launch history",
        &["privacy", "forget", "reset", "launcher"],
    ),
    entry(
        "privacy-usb",
        "USB devices",
        &[
            "privacy", "usb", "usbguard", "device", "allow", "block", "badusb",
        ],
    ),
    entry(
        "privacy-network",
        "Private DNS, browser calls and VPN leaks",
        &["privacy", "dns", "webrtc", "vpn", "leak", "oysterav"],
    ),
];
