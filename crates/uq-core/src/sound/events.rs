//! Every desktop event uQ gives a sound, grouped as Settings › Sound › Sounds shows them. Names
//! follow the freedesktop sound naming spec, so third-party apps that play the same names get the
//! same pack; events the spec has no name for get a `uq-` name and a standard fallback.

/// A group of events with one switch in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    Notifications,
    Alerts,
    Session,
    Devices,
    Feedback,
    Windows,
    Tasks,
    Terminal,
    Interface,
}

impl Group {
    pub const ALL: [Group; 9] = [
        Group::Notifications,
        Group::Alerts,
        Group::Session,
        Group::Devices,
        Group::Feedback,
        Group::Windows,
        Group::Tasks,
        Group::Terminal,
        Group::Interface,
    ];

    /// The id stored in `sounds.groups`.
    pub fn id(self) -> &'static str {
        match self {
            Group::Notifications => "notifications",
            Group::Alerts => "alerts",
            Group::Session => "session",
            Group::Devices => "devices",
            Group::Feedback => "feedback",
            Group::Windows => "windows",
            Group::Tasks => "tasks",
            Group::Terminal => "terminal",
            Group::Interface => "interface",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Group::Notifications => "Notifications",
            Group::Alerts => "Alerts and errors",
            Group::Session => "Log in, log out and lock",
            Group::Devices => "Devices, power and network",
            Group::Feedback => "Desktop feedback",
            Group::Windows => "Windows and workspaces",
            Group::Tasks => "Downloads and tasks",
            Group::Terminal => "Terminal",
            Group::Interface => "Buttons and menus",
        }
    }

    /// Whether the group plays before anyone changes it. Window and interface sounds are off:
    /// they play many times a minute.
    pub fn default_on(self) -> bool {
        !matches!(self, Group::Windows | Group::Interface)
    }

    pub fn from_id(id: &str) -> Option<Group> {
        Group::ALL.into_iter().find(|g| g.id() == id)
    }
}

/// One sound event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// The sound name (`message-new-instant`, `uq-recording-start`).
    pub name: &'static str,
    pub group: Group,
    /// What Settings shows.
    pub label: &'static str,
    /// Names tried, in order, when no theme has this one.
    pub fallbacks: &'static [&'static str],
    /// Whether it plays before anyone changes it (its group on too).
    pub default_on: bool,
}

const fn ev(
    name: &'static str,
    group: Group,
    label: &'static str,
    fallbacks: &'static [&'static str],
    default_on: bool,
) -> Event {
    Event {
        name,
        group,
        label,
        fallbacks,
        default_on,
    }
}

use Group::*;

/// Every event, in the order Settings lists them.
pub const EVENTS: [Event; 56] = [
    ev(
        "message-new-instant",
        Notifications,
        "A notification arrives",
        &["message"],
        true,
    ),
    ev(
        "message-new-email",
        Notifications,
        "New email",
        &["message-new-instant", "message"],
        true,
    ),
    ev(
        "uq-notification-urgent",
        Notifications,
        "An urgent notification",
        &["dialog-warning"],
        true,
    ),
    ev(
        "alarm-clock-elapsed",
        Notifications,
        "A reminder or alarm",
        &["bell"],
        true,
    ),
    ev(
        "phone-incoming-call",
        Notifications,
        "An incoming call",
        &["message-new-instant"],
        true,
    ),
    ev("dialog-error", Alerts, "Error", &["dialog-warning"], true),
    ev(
        "dialog-warning",
        Alerts,
        "Warning",
        &["dialog-information"],
        true,
    ),
    ev(
        "dialog-information",
        Alerts,
        "Information",
        &["message"],
        false,
    ),
    ev(
        "dialog-question",
        Alerts,
        "A question or password prompt",
        &["window-question", "dialog-information"],
        false,
    ),
    ev(
        "uq-security-threat",
        Alerts,
        "A threat is found",
        &["dialog-error"],
        true,
    ),
    ev(
        "uq-app-crashed",
        Alerts,
        "An app crashed",
        &["dialog-error"],
        true,
    ),
    ev("desktop-login", Session, "Log in", &["service-login"], true),
    ev(
        "desktop-logout",
        Session,
        "Log out",
        &["service-logout"],
        true,
    ),
    ev(
        "desktop-screen-lock",
        Session,
        "The screen locks",
        &[],
        false,
    ),
    ev(
        "desktop-screen-unlock",
        Session,
        "The screen unlocks",
        &[],
        false,
    ),
    ev("suspend-start", Session, "Going to sleep", &[], false),
    ev("suspend-resume", Session, "Waking up", &[], false),
    ev(
        "count-down",
        Session,
        "Shutdown countdown",
        &["dialog-warning"],
        true,
    ),
    ev("device-added", Devices, "A device is plugged in", &[], true),
    ev("device-removed", Devices, "A device is removed", &[], true),
    ev(
        "uq-bluetooth-connected",
        Devices,
        "A Bluetooth device connects",
        &["device-added"],
        true,
    ),
    ev(
        "power-plug",
        Devices,
        "The charger is plugged in",
        &["device-added"],
        true,
    ),
    ev(
        "power-unplug",
        Devices,
        "The charger is unplugged",
        &["device-removed"],
        true,
    ),
    ev(
        "battery-low",
        Devices,
        "The battery is low",
        &["dialog-warning"],
        true,
    ),
    ev(
        "battery-caution",
        Devices,
        "The battery is almost empty",
        &["battery-low", "dialog-warning"],
        true,
    ),
    ev(
        "battery-full",
        Devices,
        "The battery is full",
        &["complete"],
        false,
    ),
    ev(
        "network-connectivity-established",
        Devices,
        "The network connects",
        &[],
        false,
    ),
    ev(
        "network-connectivity-lost",
        Devices,
        "The network is lost",
        &["dialog-warning"],
        true,
    ),
    ev(
        "audio-volume-change",
        Feedback,
        "Changing the volume",
        &[],
        true,
    ),
    ev(
        "screen-capture",
        Feedback,
        "Taking a screenshot",
        &["camera-shutter"],
        true,
    ),
    ev(
        "uq-recording-start",
        Feedback,
        "Starting a screen recording",
        &["screen-capture"],
        true,
    ),
    ev(
        "uq-recording-stop",
        Feedback,
        "A screen recording is saved",
        &["complete"],
        true,
    ),
    ev(
        "item-deleted",
        Feedback,
        "Moving something to the bin",
        &[],
        false,
    ),
    ev("trash-empty", Feedback, "Emptying the bin", &[], true),
    ev(
        "uq-clipboard-copy",
        Feedback,
        "Copying to the clipboard",
        &[],
        false,
    ),
    ev(
        "uq-osk-key",
        Feedback,
        "On-screen keyboard keys",
        &["button-pressed"],
        false,
    ),
    ev("window-new", Windows, "A window opens", &[], true),
    ev("window-close", Windows, "A window closes", &[], true),
    ev(
        "window-minimized",
        Windows,
        "A window is minimised",
        &[],
        true,
    ),
    ev(
        "window-maximized",
        Windows,
        "A window is maximised",
        &[],
        true,
    ),
    ev(
        "desktop-switch-right",
        Windows,
        "Switching workspace",
        &["desktop-switch-left"],
        true,
    ),
    ev(
        "window-attention",
        Windows,
        "A window wants attention",
        &["bell"],
        true,
    ),
    ev(
        "complete-download",
        Tasks,
        "A download finishes",
        &["complete"],
        true,
    ),
    ev(
        "complete-copy",
        Tasks,
        "Copying or moving files finishes",
        &["complete"],
        false,
    ),
    ev(
        "complete-scan",
        Tasks,
        "A security scan finishes",
        &["complete"],
        true,
    ),
    ev(
        "software-update-available",
        Tasks,
        "Updates are available",
        &["dialog-information"],
        true,
    ),
    ev(
        "uq-update-done",
        Tasks,
        "Updates are installed",
        &["complete"],
        true,
    ),
    ev(
        "completion-fail",
        Tasks,
        "A task fails",
        &["dialog-error"],
        true,
    ),
    ev("bell-terminal", Terminal, "Terminal bell", &["bell"], true),
    ev(
        "completion-success",
        Terminal,
        "A long command finishes",
        &["complete"],
        true,
    ),
    ev(
        "uq-command-failed",
        Terminal,
        "A long command fails",
        &["completion-fail", "dialog-error"],
        true,
    ),
    ev("button-pressed", Interface, "Pressing a button", &[], true),
    ev(
        "button-toggle-on",
        Interface,
        "Turning a switch on",
        &["button-pressed"],
        true,
    ),
    ev(
        "button-toggle-off",
        Interface,
        "Turning a switch off",
        &["button-pressed"],
        true,
    ),
    ev("menu-popup", Interface, "A menu or popup opens", &[], true),
    ev(
        "audio-test-signal",
        Feedback,
        "Speaker test",
        &["bell"],
        true,
    ),
];

/// The event with this name.
pub fn event(name: &str) -> Option<&'static Event> {
    EVENTS.iter().find(|e| e.name == name)
}
