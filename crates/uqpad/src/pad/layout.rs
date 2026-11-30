//! Turns raw evdev events into [`PadEvent`]s. Pure: the device reader feeds in (type, code, value)
//! and the axis ranges it read from the kernel.
//!
//! The kernel's gamepad layout (Documentation/input/gamepad.rst) names buttons by position, and
//! most drivers follow it. Two things differ between pads and are evened out here: the d-pad is
//! either four buttons or a hat axis, and the triggers are either buttons, axes or both.

use super::{Button, PadEvent, Stick};

pub const EV_KEY: u16 = 0x01;
pub const EV_ABS: u16 = 0x03;

pub const BTN_SOUTH: u16 = 0x130;
pub const BTN_EAST: u16 = 0x131;
pub const BTN_NORTH: u16 = 0x133;
pub const BTN_WEST: u16 = 0x134;
pub const BTN_TL: u16 = 0x136;
pub const BTN_TR: u16 = 0x137;
pub const BTN_TL2: u16 = 0x138;
pub const BTN_TR2: u16 = 0x139;
pub const BTN_SELECT: u16 = 0x13a;
pub const BTN_START: u16 = 0x13b;
pub const BTN_MODE: u16 = 0x13c;
pub const BTN_THUMBL: u16 = 0x13d;
pub const BTN_THUMBR: u16 = 0x13e;
pub const BTN_DPAD_UP: u16 = 0x220;
pub const BTN_DPAD_DOWN: u16 = 0x221;
pub const BTN_DPAD_LEFT: u16 = 0x222;
pub const BTN_DPAD_RIGHT: u16 = 0x223;

pub const ABS_X: u16 = 0x00;
pub const ABS_Y: u16 = 0x01;
pub const ABS_Z: u16 = 0x02;
pub const ABS_RX: u16 = 0x03;
pub const ABS_RY: u16 = 0x04;
pub const ABS_RZ: u16 = 0x05;
pub const ABS_HAT0X: u16 = 0x10;
pub const ABS_HAT0Y: u16 = 0x11;
/// One past the highest axis read here.
pub const ABS_COUNT: usize = 0x12;

/// A trigger axis counts as pressed past this much of its travel, and released below `TRIGGER_OFF`.
const TRIGGER_ON: f32 = 0.55;
const TRIGGER_OFF: f32 = 0.35;

/// An axis's range, from `EVIOCGABS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub min: i32,
    pub max: i32,
}

impl Range {
    /// -1..1 across the range (0 at its middle).
    fn centred(self, v: i32) -> f32 {
        let span = (self.max - self.min) as f32;
        if span <= 0.0 {
            return 0.0;
        }
        (((v - self.min) as f32 / span) * 2.0 - 1.0).clamp(-1.0, 1.0)
    }

    /// 0..1 across the range.
    fn travel(self, v: i32) -> f32 {
        let span = (self.max - self.min) as f32;
        if span <= 0.0 {
            return 0.0;
        }
        ((v - self.min) as f32 / span).clamp(0.0, 1.0)
    }
}

/// What differs between brands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Quirks {
    /// The xpad driver reports X as BTN_NORTH and Y as BTN_WEST (the kernel's old BTN_X/BTN_Y
    /// names), so the two are swapped back to where they sit.
    pub swap_north_west: bool,
    /// Nintendo pads confirm with the east button (their A).
    pub confirm_east: bool,
}

impl Quirks {
    /// From the device's name and USB/Bluetooth vendor id.
    pub fn detect(name: &str, vendor: u16) -> Quirks {
        let n = name.to_ascii_lowercase();
        let xbox = vendor == 0x045e
            || ["xbox", "x-box", "xinput", "x-input"]
                .iter()
                .any(|k| n.contains(k));
        let nintendo = vendor == 0x057e
            || ["nintendo", "joy-con", "pro controller"]
                .iter()
                .any(|k| n.contains(k));
        Quirks {
            swap_north_west: xbox && !nintendo,
            confirm_east: nintendo,
        }
    }
}

/// One pad's decoder: keeps the stick positions (evdev sends one axis at a time) and which
/// buttons are down, so a trigger that is both a button and an axis is reported once.
#[derive(Debug, Clone)]
pub struct Decoder {
    ranges: [Range; ABS_COUNT],
    quirks: Quirks,
    left: (f32, f32),
    right: (f32, f32),
    down: u32,
}

impl Decoder {
    /// `ranges[axis]` for the axes the pad has; the rest are ignored if they never report.
    pub fn new(ranges: [Range; ABS_COUNT], quirks: Quirks) -> Decoder {
        Decoder {
            ranges,
            quirks,
            left: (0.0, 0.0),
            right: (0.0, 0.0),
            down: 0,
        }
    }

    /// The ranges of a usual pad (16-bit sticks, 8-bit triggers), for a device that can't be asked.
    pub fn default_ranges() -> [Range; ABS_COUNT] {
        let mut r = [Range {
            min: -32768,
            max: 32767,
        }; ABS_COUNT];
        r[ABS_Z as usize] = Range { min: 0, max: 255 };
        r[ABS_RZ as usize] = Range { min: 0, max: 255 };
        r[ABS_HAT0X as usize] = Range { min: -1, max: 1 };
        r[ABS_HAT0Y as usize] = Range { min: -1, max: 1 };
        r
    }

    pub fn quirks(&self) -> Quirks {
        self.quirks
    }

    /// Buttons held now, as [`Button::bit`]s.
    pub fn down(&self) -> u32 {
        self.down
    }

    fn set(&mut self, b: Button, pressed: bool, out: &mut Vec<PadEvent>) {
        let was = self.down & b.bit() != 0;
        if was == pressed {
            return;
        }
        if pressed {
            self.down |= b.bit();
        } else {
            self.down &= !b.bit();
        }
        out.push(PadEvent::Button(b, pressed));
    }

    fn key(&self, code: u16) -> Option<Button> {
        let swap = self.quirks.swap_north_west;
        Some(match code {
            BTN_SOUTH => Button::South,
            BTN_EAST => Button::East,
            BTN_NORTH if swap => Button::West,
            BTN_NORTH => Button::North,
            BTN_WEST if swap => Button::North,
            BTN_WEST => Button::West,
            BTN_TL => Button::L1,
            BTN_TR => Button::R1,
            BTN_TL2 => Button::L2,
            BTN_TR2 => Button::R2,
            BTN_SELECT => Button::Select,
            BTN_START => Button::Start,
            BTN_MODE => Button::Guide,
            BTN_THUMBL => Button::L3,
            BTN_THUMBR => Button::R3,
            BTN_DPAD_UP => Button::Up,
            BTN_DPAD_DOWN => Button::Down,
            BTN_DPAD_LEFT => Button::Left,
            BTN_DPAD_RIGHT => Button::Right,
            _ => return None,
        })
    }

    fn hat(&mut self, neg: Button, pos: Button, v: i32, out: &mut Vec<PadEvent>) {
        self.set(neg, v < 0, out);
        self.set(pos, v > 0, out);
    }

    fn trigger(&mut self, b: Button, travel: f32, out: &mut Vec<PadEvent>) {
        let was = self.down & b.bit() != 0;
        if !was && travel >= TRIGGER_ON {
            self.set(b, true, out);
        } else if was && travel <= TRIGGER_OFF {
            self.set(b, false, out);
        }
    }

    /// Feed one evdev event; what changed is pushed to `out`.
    pub fn feed(&mut self, kind: u16, code: u16, value: i32, out: &mut Vec<PadEvent>) {
        match kind {
            EV_KEY => {
                // Value 2 is the kernel's key repeat, which pads don't send; ignore it anyway.
                if value > 1 {
                    return;
                }
                if let Some(b) = self.key(code) {
                    self.set(b, value == 1, out);
                }
            }
            EV_ABS if (code as usize) < ABS_COUNT => {
                let r = self.ranges[code as usize];
                match code {
                    ABS_X | ABS_Y => {
                        if code == ABS_X {
                            self.left.0 = r.centred(value);
                        } else {
                            self.left.1 = r.centred(value);
                        }
                        out.push(PadEvent::Stick(Stick::Left, self.left.0, self.left.1));
                    }
                    ABS_RX | ABS_RY => {
                        if code == ABS_RX {
                            self.right.0 = r.centred(value);
                        } else {
                            self.right.1 = r.centred(value);
                        }
                        out.push(PadEvent::Stick(Stick::Right, self.right.0, self.right.1));
                    }
                    ABS_Z => self.trigger(Button::L2, r.travel(value), out),
                    ABS_RZ => self.trigger(Button::R2, r.travel(value), out),
                    ABS_HAT0X => self.hat(Button::Left, Button::Right, value, out),
                    ABS_HAT0Y => self.hat(Button::Up, Button::Down, value, out),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The pad went away: release everything it held and centre its sticks.
    pub fn release_all(&mut self, out: &mut Vec<PadEvent>) {
        for b in ALL_BUTTONS {
            self.set(b, false, out);
        }
        if self.left != (0.0, 0.0) {
            self.left = (0.0, 0.0);
            out.push(PadEvent::Stick(Stick::Left, 0.0, 0.0));
        }
        if self.right != (0.0, 0.0) {
            self.right = (0.0, 0.0);
            out.push(PadEvent::Stick(Stick::Right, 0.0, 0.0));
        }
    }
}

pub const ALL_BUTTONS: [Button; 17] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::L1,
    Button::R1,
    Button::L2,
    Button::R2,
    Button::Select,
    Button::Start,
    Button::Guide,
    Button::L3,
    Button::R3,
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
];
