//! Search entries for the Input page.

use super::*;

pub(crate) static INPUT_SETTINGS: [SearchEntry; 31] = [
    entry(
        "keyboard-layouts",
        "Keyboard layouts",
        &[
            "keyboard", "language", "layout", "qwerty", "azerty", "dvorak",
        ],
    ),
    entry(
        "layout-switch",
        "Switch layouts with",
        &["keyboard", "language", "shortcut", "alt shift", "toggle"],
    ),
    entry(
        "repeat-delay",
        "Delay before keys repeat",
        &["keyboard", "repeat", "hold", "delay"],
    ),
    entry(
        "repeat-rate",
        "Key repeat speed",
        &["keyboard", "repeat", "rate", "typing"],
    ),
    entry(
        "mouse-speed",
        "Pointer speed",
        &["mouse", "sensitivity", "cursor", "faster", "slower"],
    ),
    entry(
        "mouse-accel",
        "Pointer acceleration",
        &["mouse", "acceleration", "flat", "adaptive", "precision"],
    ),
    entry(
        "mouse-natural-scroll",
        "Natural scrolling",
        &["mouse", "scroll direction", "reverse", "wheel"],
    ),
    entry(
        "mouse-left-handed",
        "Left-handed buttons",
        &["mouse", "swap buttons", "left hand"],
    ),
    entry(
        "mouse-scroll-speed",
        "Scroll speed",
        &["mouse", "wheel", "scrolling", "faster"],
    ),
    entry(
        "touchpad-natural-scroll",
        "Natural scrolling on the touchpad",
        &["touchpad", "trackpad", "scroll direction", "reverse"],
    ),
    entry(
        "tap-to-click",
        "Tap to click",
        &["touchpad", "trackpad", "tap", "click"],
    ),
    entry(
        "disable-while-typing",
        "Turn the touchpad off while typing",
        &["touchpad", "trackpad", "palm", "typing"],
    ),
    entry(
        "touchpad-scroll-speed",
        "Touchpad scroll speed",
        &["touchpad", "trackpad", "scrolling", "two finger"],
    ),
    entry(
        "device-overrides",
        "Settings for one pointing device",
        &["mouse", "touchpad", "trackball", "per device", "device"],
    ),
    entry(
        "gestures",
        "Touchpad gestures",
        &[
            "gesture",
            "swipe",
            "pinch",
            "fingers",
            "three fingers",
            "four fingers",
            "touchpad",
            "trackpad",
        ],
    ),
    entry(
        "gesture-swipe-distance",
        "Swipe distance",
        &["swipe", "gesture", "workspace", "how far", "sensitivity"],
    ),
    entry(
        "gesture-swipe-invert",
        "Reverse swipe direction",
        &[
            "swipe",
            "gesture",
            "natural",
            "invert",
            "reverse",
            "direction",
        ],
    ),
    entry(
        "gesture-swipe-create",
        "Swipe past the last workspace to make a new one",
        &[
            "swipe",
            "gesture",
            "new workspace",
            "create",
            "empty workspace",
        ],
    ),
    entry(
        "gesture-swipe-cancel",
        "How far to swipe before it switches",
        &["swipe", "gesture", "cancel", "threshold", "halfway"],
    ),
    entry(
        "caps-lock",
        "Caps Lock key",
        &["escape", "ctrl", "control", "remap", "swap", "modifier"],
    ),
    entry(
        "compose-key",
        "Compose key",
        &["accents", "special characters", "multi key", "é"],
    ),
    entry(
        "third-level",
        "Key for a key's extra character",
        &["altgr", "alt gr", "third level", "euro", "symbols"],
    ),
    entry(
        "numlock",
        "Num Lock on when you log in",
        &["number pad", "keypad", "numpad"],
    ),
    entry(
        "tap-and-drag",
        "Tap and drag",
        &["touchpad", "drag", "double tap"],
    ),
    entry(
        "drag-lock",
        "Keep dragging when a finger lifts",
        &["touchpad", "drag lock", "tap"],
    ),
    entry(
        "touchpad-right-click",
        "Right-click on the touchpad",
        &[
            "two finger click",
            "secondary click",
            "clickfinger",
            "corner",
        ],
    ),
    entry(
        "touchpad-middle-click",
        "Left and right together make a middle click",
        &["middle button", "paste", "emulation", "touchpad"],
    ),
    entry(
        "touchpad-scroll-method",
        "Scroll with two fingers or the edge",
        &["edge scrolling", "two finger", "touchpad"],
    ),
    entry(
        "focus-follows-pointer",
        "Windows take the keyboard under the pointer",
        &[
            "focus follows mouse",
            "sloppy focus",
            "click to focus",
            "hover",
        ],
    ),
    entry(
        "hide-pointer-typing",
        "Hide the pointer while typing",
        &["cursor", "mouse", "hide"],
    ),
    entry(
        "hide-pointer-idle",
        "Hide the pointer when it stays still",
        &["cursor", "mouse", "timeout", "unclutter"],
    ),
];
