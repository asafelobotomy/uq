//! uqRadial on the controller. A click of the left stick opens the ring (Select held, the same
//! click is still the notification centre). Two ways to use it:
//! - hold the click, point a stick at an item, let go: that item runs (a weapon-wheel flick);
//! - tap the click: the ring stays open; a stick, the d-pad or the bumpers aim, A runs the item,
//!   B or another click closes it.
//!
//! While the ring is open every button belongs to it, and the sticks aim instead of moving the
//! pointer or scrolling. Both stick clicks together (the pause chord) close it again.

use super::action::{RadialDo, ShellEvent};
use super::{Action, Button, Mapper};

/// A stick counts as pointing at an item past this much of its travel.
const AIM_ON: f32 = 0.5;
/// Angles go out in steps this many degrees wide, so a resting thumb doesn't flood the shell.
const AIM_STEP: u16 = 3;

#[derive(Debug, Default)]
pub(super) struct RadialState {
    pub(super) open: bool,
    /// The left stick's click is held since it opened the ring.
    held: bool,
    /// A stick or the d-pad has pointed at an item since the ring opened.
    aimed: bool,
    /// The last angle sent.
    angle: Option<u16>,
}

fn radial(r: RadialDo) -> Action {
    Action::Shell(ShellEvent::Radial(r))
}

/// Degrees clockwise from the top for a direction (screen y grows downwards), in AIM_STEPs.
pub fn angle_of(x: f32, y: f32) -> u16 {
    let deg = x.atan2(-y).to_degrees().rem_euclid(360.0);
    ((deg / AIM_STEP as f32).round() as u16 * AIM_STEP) % 360
}

impl Mapper {
    /// uqRadial is open.
    pub fn radial(&self) -> bool {
        self.radial.open
    }

    /// The shell opened the ring itself (from the keyboard) or closed it.
    pub fn set_radial(&mut self, open: bool) {
        if !open {
            self.radial = RadialState::default();
        } else if !self.radial.open {
            self.radial.open = true;
        }
    }

    fn radial_end(&mut self, how: RadialDo, out: &mut Vec<Action>) {
        self.radial = RadialState::default();
        out.push(radial(how));
    }

    fn radial_aim(&mut self, x: f32, y: f32, out: &mut Vec<Action>) {
        let a = angle_of(x, y);
        self.radial.aimed = true;
        if self.radial.angle != Some(a) {
            self.radial.angle = Some(a);
            out.push(radial(RadialDo::Aim(a)));
        }
    }

    /// The d-pad aims like a stick: up and right together point between them.
    fn radial_dpad(&mut self, out: &mut Vec<Action>) {
        let on = |b: Button| if self.is_held(b) { 1.0 } else { 0.0 };
        let x = on(Button::Right) - on(Button::Left);
        let y = on(Button::Down) - on(Button::Up);
        if x != 0.0 || y != 0.0 {
            self.radial_aim(x, y, out);
        }
    }

    /// A button press, `b` with confirm and back already where this pad has them. True when
    /// the ring took it.
    pub(super) fn radial_press(&mut self, raw: Button, b: Button, out: &mut Vec<Action>) -> bool {
        if !self.radial.open {
            if raw != Button::L3 || self.is_held(Button::Select) || self.is_held(Button::R3) {
                return false;
            }
            if self.bar {
                self.leave_bar(out);
            }
            self.radial = RadialState {
                open: true,
                held: true,
                ..RadialState::default()
            };
            out.push(radial(RadialDo::Open));
            return true;
        }
        match b {
            Button::Up | Button::Down | Button::Left | Button::Right => self.radial_dpad(out),
            Button::South => self.radial_end(RadialDo::Pick, out),
            Button::East | Button::L3 | Button::R3 => self.radial_end(RadialDo::Close, out),
            Button::L1 => out.push(radial(RadialDo::Step(false))),
            Button::R1 => out.push(radial(RadialDo::Step(true))),
            // Select's release mustn't start the bar walk behind the ring.
            Button::Select => self.select_used = true,
            _ => {}
        }
        true
    }

    /// A button came up. Letting go of the click that opened the ring runs what was aimed at;
    /// with nothing aimed at (a tap), the ring stays open.
    pub(super) fn radial_lift(&mut self, raw: Button, out: &mut Vec<Action>) {
        if raw == Button::L3 && self.radial.open && self.radial.held {
            self.radial.held = false;
            if self.radial.aimed {
                self.radial_end(RadialDo::Pick, out);
            }
        }
    }

    /// A stick moved while the ring is open: either stick aims.
    pub(super) fn radial_stick(&mut self, x: f32, y: f32, out: &mut Vec<Action>) {
        if (x * x + y * y).sqrt() >= AIM_ON {
            self.radial_aim(x, y, out);
        }
    }
}
