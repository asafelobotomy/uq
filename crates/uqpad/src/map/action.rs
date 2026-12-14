//! What the mapper asks for: keys, clicks, pointer movement, compositor commands and messages to
//! the shell.

/// Modifier bits for a key press.
pub mod mods {
    pub const NONE: u8 = 0;
    pub const SHIFT: u8 = 1;
    pub const CTRL: u8 = 2;
    pub const ALT: u8 = 4;
    pub const SUPER: u8 = 8;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const fn name(self) -> &'static str {
        match self {
            Dir::Up => "up",
            Dir::Down => "down",
            Dir::Left => "left",
            Dir::Right => "right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mouse {
    Left,
    Right,
    Middle,
}

/// A message for the shell (the on-screen keyboard and the bar walk live there).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellEvent {
    OskToggle,
    OskClose,
    /// Move the highlighted key.
    OskNav(Dir),
    /// The highlighted key goes down or comes up.
    OskPress(bool),
    /// Letters to symbols and back.
    OskLayer,
    /// Shift is held (the keyboard shows and types capitals meanwhile) or let go.
    OskShift(bool),
    /// Start walking the bar: the pointer jumps from one thing on it to the next.
    BarEnter,
    BarNav(Dir),
    BarLeave,
    /// Step to the next thing that way in the open panel.
    PanelNav(Dir),
    /// Open or close one of the shell's surfaces: "lookseedo", "appmenu", "quicksettings",
    /// "notifcentre", "powermenu" or "switcher".
    Surface(&'static str),
    /// Select has been held on its own for a moment: show the card of what the buttons do, or
    /// hide it when Select comes up.
    Guide(bool),
    /// uqRadial, the ring of shortcuts the left stick's click opens.
    Radial(RadialDo),
}

/// What happens on uqRadial's ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialDo {
    Open,
    Close,
    /// Run the item that is aimed at, and close.
    Pick,
    /// Aim at the item at this angle: degrees clockwise from the top.
    Aim(u16),
    /// Aim at the next item round (true) or the one before.
    Step(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Press or release a key, by xkb keysym name, on the virtual keyboard.
    Key {
        key: &'static str,
        mods: u8,
        down: bool,
    },
    Click {
        button: Mouse,
        down: bool,
    },
    /// Move the pointer by this many pixels.
    Motion {
        dx: f64,
        dy: f64,
    },
    /// Scroll by this much (15 is one notch of a wheel).
    Scroll {
        dx: f64,
        dy: f64,
    },
    /// Turn the wheel this many notches (down is positive).
    Wheel(i32),
    /// Lua for the compositor (`hyprctl eval`).
    Hypr(&'static str),
    Shell(ShellEvent),
    /// The pause chord: switch controller control off or back on.
    TogglePause,
}

impl Action {
    pub const fn key(key: &'static str, down: bool) -> Action {
        Action::Key {
            key,
            mods: mods::NONE,
            down,
        }
    }

    /// The action that undoes this one when its button comes up, if it holds something down.
    pub fn release(&self) -> Option<Action> {
        match *self {
            Action::Key {
                key,
                mods,
                down: true,
            } => Some(Action::Key {
                key,
                mods,
                down: false,
            }),
            Action::Click { button, down: true } => Some(Action::Click {
                button,
                down: false,
            }),
            Action::Shell(ShellEvent::OskPress(true)) => {
                Some(Action::Shell(ShellEvent::OskPress(false)))
            }
            Action::Shell(ShellEvent::OskShift(true)) => {
                Some(Action::Shell(ShellEvent::OskShift(false)))
            }
            _ => None,
        }
    }
}

/// The compositor commands the controller uses. The `uq.*` helpers are the ones the keyboard
/// shortcuts call (config/hypr/base.lua), so both act the same in every layout.
pub mod lua {
    pub const FOCUS_UP: &str = r#"uq.focus("up")"#;
    pub const FOCUS_DOWN: &str = r#"uq.focus("down")"#;
    pub const FOCUS_LEFT: &str = r#"uq.focus("left")"#;
    pub const FOCUS_RIGHT: &str = r#"uq.focus("right")"#;
    pub const MOVE_UP: &str = r#"uq.move("up")"#;
    pub const MOVE_DOWN: &str = r#"uq.move("down")"#;
    pub const MOVE_LEFT: &str = r#"uq.move("left")"#;
    pub const MOVE_RIGHT: &str = r#"uq.move("right")"#;
    pub const FLOAT: &str = "uq.float()";
    pub const CLOSE: &str = "hl.dispatch(hl.dsp.window.close())";
    pub const MAXIMISE: &str = r#"hl.dispatch(hl.dsp.window.fullscreen({ mode = "maximized" }))"#;
    pub const WORKSPACE_PREV: &str = r#"hl.dispatch(hl.dsp.focus({ workspace = "e-1" }))"#;
    pub const WORKSPACE_NEXT: &str = r#"hl.dispatch(hl.dsp.focus({ workspace = "e+1" }))"#;
    pub const SEND_PREV: &str = r#"hl.dispatch(hl.dsp.window.move({ workspace = "r-1" }))"#;
    pub const SEND_NEXT: &str = r#"hl.dispatch(hl.dsp.window.move({ workspace = "r+1" }))"#;
    /// The next of uQ's six layouts on this workspace.
    pub const NEXT_LAYOUT: &str = concat!(
        r#"local o = { "dwindle", "master", "scrolling", "monocle", "grid", "columns" } "#,
        r#"local ok, ws = pcall(hl.get_active_workspace) "#,
        r#"local cur = ok and ws and ws.tiled_layout or "" "#,
        r#"local n = 1 for i, v in ipairs(o) do if v == cur then n = i % #o + 1 end end "#,
        r#"hl.dispatch(hl.dsp.exec_cmd("uqctl layout set current " .. o[n]))"#
    );

    pub const fn focus(d: super::Dir) -> &'static str {
        match d {
            super::Dir::Up => FOCUS_UP,
            super::Dir::Down => FOCUS_DOWN,
            super::Dir::Left => FOCUS_LEFT,
            super::Dir::Right => FOCUS_RIGHT,
        }
    }

    pub const fn shift(d: super::Dir) -> &'static str {
        match d {
            super::Dir::Up => MOVE_UP,
            super::Dir::Down => MOVE_DOWN,
            super::Dir::Left => MOVE_LEFT,
            super::Dir::Right => MOVE_RIGHT,
        }
    }
}
