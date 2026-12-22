//! uqRadial: the ring of shortcuts a controller opens with a click of the left stick (or the
//! keyboard with SUPER+`). What can go on it, the ring a new install starts with, and the items
//! as the shell draws them.
//!
//! A ring is a list of strings in `uqpad.toml` (`radial = [...]`): a built-in action's id
//! (`appmenu`, `screenshot`, …), `app:<desktop id>` for an app, or `cmd:<command line>` for a
//! command of the owner's own. uqpad sends the shell the ring with labels and icons filled in
//! (`{"ev": "radial", "do": "items", "items": [...]}`); the shell runs what is picked.

use serde_json::{Value, json};

/// How the shell runs a built-in action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// One of the shell's own doors, by the name of its `uq:<name>` global shortcut.
    Shell(&'static str),
    /// A program, started on its own.
    Exec(&'static [&'static str]),
    /// Something done to the window that had the focus: "close", "float" or "maximise".
    Window(&'static str),
}

pub struct Builtin {
    pub id: &'static str,
    pub label: &'static str,
    /// A freedesktop icon name.
    pub icon: &'static str,
    pub run: Run,
}

const fn b(id: &'static str, label: &'static str, icon: &'static str, run: Run) -> Builtin {
    Builtin {
        id,
        label,
        icon,
        run,
    }
}

/// Everything the ring can hold besides apps and commands, in the order Settings offers them.
pub const BUILTINS: [Builtin; 26] = [
    b(
        "appmenu",
        "App menu",
        "applications-all",
        Run::Shell("appmenu"),
    ),
    b(
        "lookseedo",
        "look=see>do_",
        "system-search",
        Run::Shell("lookseedo"),
    ),
    b(
        "switcher",
        "Switch windows",
        "preferences-system-windows",
        Run::Shell("switcher"),
    ),
    b(
        "overview",
        "All workspaces",
        "view-grid",
        Run::Shell("overview"),
    ),
    b(
        "osk",
        "On-screen keyboard",
        "input-keyboard",
        Run::Shell("osk"),
    ),
    b(
        "quicksettings",
        "Quick settings",
        "preferences-system",
        Run::Shell("quick-settings"),
    ),
    b(
        "notifications",
        "Notifications",
        "preferences-desktop-notification",
        Run::Shell("notif-centre"),
    ),
    b(
        "powermenu",
        "Power menu",
        "system-shutdown",
        Run::Shell("power-menu"),
    ),
    b(
        "clipboard",
        "Clipboard history",
        "edit-paste",
        Run::Shell("clip"),
    ),
    b("emoji", "Emoji", "face-smile", Run::Shell("emoji")),
    b(
        "calculator",
        "Calculator",
        "accessories-calculator",
        Run::Shell("calc"),
    ),
    b(
        "lock",
        "Lock the screen",
        "system-lock-screen",
        Run::Shell("lock"),
    ),
    b(
        "window-menu",
        "Window menu",
        "window",
        Run::Shell("window-menu"),
    ),
    b(
        "play-pause",
        "Play or pause",
        "media-playback-start",
        Run::Shell("media-play-pause"),
    ),
    b(
        "next-track",
        "Next track",
        "media-skip-forward",
        Run::Shell("media-next"),
    ),
    b(
        "mute",
        "Mute or unmute",
        "audio-volume-muted",
        Run::Shell("mute"),
    ),
    b(
        "mic-mute",
        "Microphone on or off",
        "microphone-sensitivity-muted",
        Run::Shell("mic-mute"),
    ),
    b(
        "screenshot",
        "Screenshot",
        "applets-screenshooter",
        Run::Exec(&["uq-screenshot", "print"]),
    ),
    b(
        "screenshot-screen",
        "Screenshot the screen",
        "video-display",
        Run::Exec(&["uq-screenshot", "screen"]),
    ),
    b(
        "read",
        "Copy text from the screen",
        "edit-copy",
        Run::Exec(&["uqctl", "read", "pick"]),
    ),
    b(
        "record",
        "Record the screen",
        "media-record",
        Run::Exec(&["uq-record"]),
    ),
    b(
        "terminal",
        "Terminal",
        "utilities-terminal",
        Run::Exec(&["uqctl", "launch", "--terminal"]),
    ),
    b(
        "settings",
        "Settings",
        "preferences-system",
        Run::Exec(&["uqctl", "settings"]),
    ),
    b(
        "close",
        "Close the window",
        "window-close",
        Run::Window("close"),
    ),
    b(
        "float",
        "Float or tile the window",
        "window-duplicate",
        Run::Window("float"),
    ),
    b(
        "maximise",
        "Full window",
        "window-maximize",
        Run::Window("maximise"),
    ),
];

/// The ring a new install starts with: eight, one at each point of the compass, from the top
/// round clockwise.
pub const DEFAULT_RING: [&str; 8] = [
    "appmenu",
    "lookseedo",
    "osk",
    "screenshot",
    "notifications",
    "quicksettings",
    "powermenu",
    "switcher",
];

/// The most a ring holds: more and the slices get too thin to aim at with a stick.
pub const MAX_ITEMS: usize = 12;

pub fn default_ring() -> Vec<String> {
    DEFAULT_RING.iter().map(|s| s.to_string()).collect()
}

pub fn builtin(id: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.id == id)
}

/// A desktop id as uQ's launcher takes it: a file name, with or without `.desktop`.
fn valid_app(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 255
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

/// Whether `item` can go on the ring, and if not, why.
pub fn check(item: &str) -> Result<(), String> {
    if let Some(id) = item.strip_prefix("app:") {
        return if valid_app(id) {
            Ok(())
        } else {
            Err(format!("{id:?} is not an app's desktop id"))
        };
    }
    if let Some(cmd) = item.strip_prefix("cmd:") {
        let c = cmd.trim();
        return if c.is_empty() || c.len() > 512 || c.contains('\n') {
            Err("a command must be one line of 1 to 512 characters".into())
        } else {
            Ok(())
        };
    }
    match builtin(item) {
        Some(_) => Ok(()),
        None => Err(format!(
            "unknown item {item:?}: use a built-in action, app:<desktop id> or cmd:<command>"
        )),
    }
}

/// A command's label: its program's name.
fn cmd_label(cmd: &str) -> String {
    let first = cmd.split_whitespace().next().unwrap_or(cmd);
    first.rsplit('/').next().unwrap_or(first).to_string()
}

/// One ring item as the shell draws and runs it. `None` for one that can't go on the ring (a
/// hand edit gone wrong): it is left out rather than shown broken.
pub fn item(entry: &str) -> Option<Value> {
    check(entry).ok()?;
    if let Some(id) = entry.strip_prefix("app:") {
        // The shell fills in the app's own name and icon from its desktop entry.
        return Some(json!({"id": entry, "kind": "app", "arg": id, "label": "", "icon": ""}));
    }
    if let Some(cmd) = entry.strip_prefix("cmd:") {
        let cmd = cmd.trim();
        return Some(json!({
            "id": entry, "kind": "cmd", "arg": cmd,
            "label": cmd_label(cmd), "icon": "system-run",
        }));
    }
    let b = builtin(entry)?;
    let (kind, arg) = match b.run {
        Run::Shell(name) => ("shell", json!(name)),
        Run::Exec(argv) => ("exec", json!(argv)),
        Run::Window(what) => ("window", json!(what)),
    };
    Some(json!({"id": b.id, "kind": kind, "arg": arg, "label": b.label, "icon": b.icon}))
}

/// The ring as the shell gets it: what can't go on it is dropped, then the first
/// [`MAX_ITEMS`]. Duplicates stay out too.
pub fn items(ring: &[String]) -> Vec<Value> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for e in ring {
        if seen.contains(&e.as_str()) {
            continue;
        }
        if let Some(v) = item(e) {
            seen.push(e);
            out.push(v);
            if out.len() == MAX_ITEMS {
                break;
            }
        }
    }
    out
}

/// The event that hands the shell the ring.
pub fn items_event(ring: &[String]) -> Value {
    json!({"ev": "radial", "do": "items", "items": items(ring)})
}

/// Every built-in action, for Settings and `uqctl pad radial list`.
pub fn catalogue() -> Value {
    Value::Array(
        BUILTINS
            .iter()
            .map(|b| json!({"id": b.id, "label": b.label, "icon": b.icon}))
            .collect(),
    )
}
