//! The socket `uqpad` listens on (`$XDG_RUNTIME_DIR/uq/uqpad.sock`, owner only).
//!
//! One JSON object per line each way. A request is `{"cmd": "...", ...}`; the reply is one line,
//! `{"ok": true, ...}` or `{"ok": false, "error": "..."}`. After `watch` the connection also
//! gets a line `{"ev": "...", ...}` for every event (the shell keeps one such connection for the
//! on-screen keyboard and the bar walk, and sends its commands down the same one).

use crate::map::{Dir, RadialDo, ShellEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyState {
    Down,
    Up,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    /// Keep the connection and stream events.
    Watch,
    /// A key by xkb name or a single character. No `state` is a press and release.
    Key {
        key: String,
        /// "shift", "ctrl", "alt", "super".
        #[serde(default)]
        mods: Vec<String>,
        #[serde(default)]
        state: Option<KeyState>,
    },
    /// Type text.
    Text {
        text: String,
    },
    /// Put the pointer at x,y of a layout w by h pixels.
    Pointer {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
    },
    /// Click where the pointer is: "left" (the default), "right" or "middle". The keyboard's walk
    /// along the bar clicks this way, as the controller's does.
    Click {
        #[serde(default)]
        button: Option<String>,
    },
    /// Start moving or resizing the focused window with the arrow keys (`uq.arrange()`): the
    /// window's menu offers it.
    Arrange,
    /// Turn the wheel where the pointer is: negative is up (a slider goes up), positive down.
    Wheel {
        steps: i32,
    },
    /// The on-screen keyboard opened or closed.
    Osk {
        open: bool,
    },
    /// The bar walk is on a stop, or over (nothing to walk to).
    Bar {
        active: bool,
    },
    /// A panel the shell can walk (a popup, the Control Center) is open, or the last one closed.
    Panel {
        open: bool,
    },
    /// uqRadial opened (from the keyboard, say) or closed in the shell: the controller's buttons
    /// work it while it is open.
    Radial {
        open: bool,
    },
    /// Switch controller control off or on by hand.
    Pause {
        paused: bool,
    },
    Status,
    /// Read `uqpad.toml` again.
    Reload,
}

pub fn mods_of(names: &[String]) -> u8 {
    use crate::map::mods::{ALT, CTRL, SHIFT, SUPER};
    names.iter().fold(0, |m, n| {
        m | match n.as_str() {
            "shift" => SHIFT,
            "ctrl" => CTRL,
            "alt" => ALT,
            "super" => SUPER,
            _ => 0,
        }
    })
}

fn nav(what: &str, d: Dir) -> Value {
    json!({"ev": what, "do": "nav", "dir": d.name()})
}

/// A pad is in use (the shell holds the idle timers off for a while).
pub fn activity() -> Value {
    json!({"ev": "activity"})
}

/// A text field took the keyboard (`show`) or let it go (`hide`): the on-screen keyboard follows.
pub fn auto_osk(show: bool) -> Value {
    json!({"ev": "osk", "do": if show { "auto-show" } else { "auto-hide" }})
}

/// A shell event as its line.
pub fn shell_event(e: ShellEvent) -> Value {
    match e {
        ShellEvent::OskToggle => json!({"ev": "osk", "do": "toggle"}),
        ShellEvent::OskClose => json!({"ev": "osk", "do": "close"}),
        ShellEvent::OskNav(d) => nav("osk", d),
        ShellEvent::OskPress(down) => {
            json!({"ev": "osk", "do": if down { "press" } else { "release" }})
        }
        ShellEvent::OskShift(on) => {
            json!({"ev": "osk", "do": "shift", "dir": if on { "on" } else { "off" }})
        }
        ShellEvent::OskLayer => json!({"ev": "osk", "do": "layer"}),
        ShellEvent::BarEnter => json!({"ev": "bar", "do": "enter"}),
        ShellEvent::BarNav(d) => nav("bar", d),
        ShellEvent::BarLeave => json!({"ev": "bar", "do": "leave"}),
        ShellEvent::PanelNav(d) => nav("panel", d),
        ShellEvent::Surface(name) => json!({"ev": "shell", "do": "toggle", "dir": name}),
        ShellEvent::Guide(on) => json!({"ev": "guide", "do": if on { "show" } else { "hide" }}),
        ShellEvent::Radial(r) => match r {
            RadialDo::Open => json!({"ev": "radial", "do": "open"}),
            RadialDo::Close => json!({"ev": "radial", "do": "close"}),
            RadialDo::Pick => json!({"ev": "radial", "do": "pick"}),
            RadialDo::Aim(deg) => json!({"ev": "radial", "do": "aim", "dir": deg.to_string()}),
            RadialDo::Step(next) => {
                json!({"ev": "radial", "do": "step", "dir": if next { "next" } else { "prev" }})
            }
        },
    }
}
