//! Which button does what, in each of the controller's four situations. Pure tables: the
//! [`Mapper`](super::Mapper) picks the situation and keeps track of what is held.
//!
//! `confirm` and `back` are the south and east buttons (A and B on an Xbox pad), swapped for
//! pads that confirm with east (Nintendo).

use super::action::{Action, Dir, Mouse, ShellEvent, lua, mods};
use crate::pad::Button;

pub fn dir_of(b: Button) -> Option<Dir> {
    Some(match b {
        Button::Up => Dir::Up,
        Button::Down => Dir::Down,
        Button::Left => Dir::Left,
        Button::Right => Dir::Right,
        _ => return None,
    })
}

const fn arrow(d: Dir) -> &'static str {
    match d {
        Dir::Up => "Up",
        Dir::Down => "Down",
        Dir::Left => "Left",
        Dir::Right => "Right",
    }
}

/// The buttons with the face pair put where this pad's owner expects confirm and back.
pub fn positional(b: Button, confirm_east: bool) -> Button {
    match (b, confirm_east) {
        (Button::South, true) => Button::East,
        (Button::East, true) => Button::South,
        _ => b,
    }
}

/// The desktop: arrows, Enter and Escape, Tab, clicks, and the shell's surfaces.
pub fn normal(b: Button) -> Option<Action> {
    if let Some(d) = dir_of(b) {
        return Some(Action::key(arrow(d), true));
    }
    Some(match b {
        Button::South => Action::key("Return", true),
        Button::East => Action::key("Escape", true),
        Button::West => Action::Shell(ShellEvent::OskToggle),
        Button::North => Action::Shell(ShellEvent::Surface("lookseedo")),
        Button::L1 => Action::Key {
            key: "Tab",
            mods: mods::SHIFT,
            down: true,
        },
        Button::R1 => Action::key("Tab", true),
        Button::L2 => Action::Click {
            button: Mouse::Right,
            down: true,
        },
        Button::R2 => Action::Click {
            button: Mouse::Left,
            down: true,
        },
        Button::R3 => Action::Click {
            button: Mouse::Middle,
            down: true,
        },
        Button::Start => Action::Shell(ShellEvent::Surface("appmenu")),
        // The home button switches windows, like Alt+Tab. (On a pad without one, the bar walk
        // reaches the same windows: their tabs on the bar.)
        Button::Guide => Action::Shell(ShellEvent::Surface("switcher")),
        _ => return None,
    })
}

/// With Select held: windows, workspaces and layouts.
pub fn with_select(b: Button) -> Option<Action> {
    if let Some(d) = dir_of(b) {
        return Some(Action::Hypr(lua::focus(d)));
    }
    let surface = |name| Some(Action::Shell(ShellEvent::Surface(name)));
    Some(Action::Hypr(match b {
        Button::South => lua::MAXIMISE,
        Button::East => lua::CLOSE,
        Button::West => lua::FLOAT,
        Button::North => lua::NEXT_LAYOUT,
        Button::L1 => lua::WORKSPACE_PREV,
        Button::R1 => lua::WORKSPACE_NEXT,
        Button::L2 => lua::SEND_PREV,
        Button::R2 => lua::SEND_NEXT,
        Button::Start => return surface("powermenu"),
        Button::L3 => return surface("notifcentre"),
        Button::R3 => return surface("quicksettings"),
        _ => return None,
    }))
}

/// While the on-screen keyboard is up. `None` falls through to [`normal`] (the pointer buttons).
/// The d-pad is not here: it moves the highlighted key, with a repeat the mapper times.
pub fn osk(b: Button) -> Option<Action> {
    Some(match b {
        Button::South => Action::Shell(ShellEvent::OskPress(true)),
        Button::East => Action::Shell(ShellEvent::OskClose),
        Button::West => Action::key("BackSpace", true),
        Button::North => Action::key("space", true),
        Button::L1 => Action::key("Left", true),
        Button::R1 => Action::key("Right", true),
        Button::L2 => Action::Shell(ShellEvent::OskShift(true)),
        Button::Start => Action::key("Return", true),
        Button::R3 => Action::Shell(ShellEvent::OskLayer),
        _ => return None,
    })
}

/// In a shell panel the pointer sits on the thing the ring is on, so confirm clicks it. The
/// d-pad steps (the mapper), and every other button is as on the desktop.
pub fn panel(b: Button) -> Option<Action> {
    (b == Button::South).then_some(Action::Click {
        button: Mouse::Left,
        down: true,
    })
}

/// How a bar-walk button ends: stay on the bar, or leave it before or after acting.
pub enum BarStep {
    Stay(Vec<Action>),
    /// Act, then leave (a click opened something, and the arrows now belong to it).
    ActAndLeave(Vec<Action>),
    Leave,
    /// Leave, then treat the button as on the desktop.
    LeaveAndPass,
}

/// Walking the bar: left and right step along it, up and down turn the wheel on what is under
/// the pointer (volume, brightness), confirm clicks it and West opens its menu.
pub fn bar(b: Button) -> BarStep {
    match b {
        Button::Left | Button::Right => BarStep::Stay(Vec::new()),
        Button::Up => BarStep::Stay(vec![Action::Wheel(-1)]),
        Button::Down => BarStep::Stay(vec![Action::Wheel(1)]),
        Button::South | Button::R2 => BarStep::ActAndLeave(vec![Action::Click {
            button: Mouse::Left,
            down: true,
        }]),
        Button::West | Button::L2 => BarStep::ActAndLeave(vec![Action::Click {
            button: Mouse::Right,
            down: true,
        }]),
        Button::East => BarStep::Leave,
        _ => BarStep::LeaveAndPass,
    }
}
