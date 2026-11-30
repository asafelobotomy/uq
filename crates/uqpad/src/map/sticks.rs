//! Stick maths: a round dead zone, a curve that makes small movements precise, and the left
//! stick read as a direction for stepping through keys.

use super::Dir;
use crate::pad::Stick;

/// Pointer speed at full tilt, in pixels a second.
const POINTER_MAX: f32 = 1500.0;
/// Scroll speed at full tilt (15 is one wheel notch).
const SCROLL_MAX: f32 = 420.0;
/// The left stick counts as pushed a direction past this, and as back at the centre below `FLICK_OFF`.
const FLICK_ON: f32 = 0.62;
const FLICK_OFF: f32 = 0.38;

/// What a left-stick movement means when it is read as a direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flick {
    /// Newly pushed this way.
    To(Dir),
    /// Came back to the centre.
    Centre,
    None,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Sticks {
    /// After the dead zone and curve: each -1..1.
    left: (f32, f32),
    right: (f32, f32),
    flick: Option<Dir>,
    /// Movement smaller than a pixel, carried to the next tick so slow movement isn't lost.
    carry: (f32, f32),
}

/// Zero inside the dead zone, then a squared ramp to 1 at the rim, keeping the direction.
fn shape(x: f32, y: f32, deadzone: f32) -> (f32, f32) {
    let dz = deadzone.clamp(0.0, 0.9);
    let len = (x * x + y * y).sqrt();
    if len <= dz || len == 0.0 {
        return (0.0, 0.0);
    }
    let t = ((len - dz) / (1.0 - dz)).min(1.0);
    let gain = t * t / len;
    (x * gain, y * gain)
}

impl Sticks {
    pub fn set(&mut self, s: Stick, x: f32, y: f32, deadzone: f32) -> Flick {
        match s {
            Stick::Right => {
                self.right = shape(x, y, deadzone);
                if self.right == (0.0, 0.0) {
                    self.carry = (0.0, 0.0);
                }
                Flick::None
            }
            Stick::Left => {
                self.left = shape(x, y, deadzone);
                let len = (x * x + y * y).sqrt();
                let dir = if x.abs() >= y.abs() {
                    if x < 0.0 { Dir::Left } else { Dir::Right }
                } else if y < 0.0 {
                    Dir::Up
                } else {
                    Dir::Down
                };
                match self.flick {
                    None if len >= FLICK_ON => {
                        self.flick = Some(dir);
                        Flick::To(dir)
                    }
                    Some(_) if len <= FLICK_OFF => {
                        self.flick = None;
                        Flick::Centre
                    }
                    _ => Flick::None,
                }
            }
        }
    }

    pub fn active(&self) -> bool {
        self.left != (0.0, 0.0) || self.right != (0.0, 0.0)
    }

    /// The pointer's movement over `dt` seconds, in whole and part pixels.
    pub fn pointer(&mut self, dt: f32, speed: f32) -> Option<(f64, f64)> {
        if self.right == (0.0, 0.0) {
            return None;
        }
        let k = POINTER_MAX * speed.clamp(0.1, 5.0) * dt;
        let (x, y) = (
            self.right.0 * k + self.carry.0,
            self.right.1 * k + self.carry.1,
        );
        // Whole pixels go out now; the rest waits, so a gentle tilt still creeps along.
        let (wx, wy) = (x.trunc(), y.trunc());
        self.carry = (x - wx, y - wy);
        (wx != 0.0 || wy != 0.0).then_some((wx as f64, wy as f64))
    }

    pub fn scroll(&self, dt: f32, speed: f32) -> Option<(f64, f64)> {
        if self.left == (0.0, 0.0) {
            return None;
        }
        let k = SCROLL_MAX * speed.clamp(0.1, 5.0) * dt;
        Some(((self.left.0 * k) as f64, (self.left.1 * k) as f64))
    }
}
