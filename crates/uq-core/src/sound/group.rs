//! The groups of sound events, each with one switch in Settings › Sound › Sounds.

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
