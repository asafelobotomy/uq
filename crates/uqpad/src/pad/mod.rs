//! Gamepads: what a button or stick is called here, and reading them from evdev.

pub mod evdev;
pub mod layout;
pub mod watch;

/// A button by where it sits (an Xbox pad's names in the comments), so every brand maps the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    /// A on Xbox, Cross on PlayStation, B on Nintendo.
    South,
    /// B on Xbox, Circle, A on Nintendo.
    East,
    /// X on Xbox, Square, Y on Nintendo.
    West,
    /// Y on Xbox, Triangle, X on Nintendo.
    North,
    L1,
    R1,
    L2,
    R2,
    /// View, Share, Minus.
    Select,
    /// Menu, Options, Plus.
    Start,
    /// The Xbox, PS or Home button.
    Guide,
    L3,
    R3,
    Up,
    Down,
    Left,
    Right,
}

impl Button {
    pub const fn bit(self) -> u32 {
        1 << self as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stick {
    Left,
    Right,
}

/// One change on a pad, with sticks already scaled to -1..1 (right and down positive).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PadEvent {
    Button(Button, bool),
    Stick(Stick, f32, f32),
}
