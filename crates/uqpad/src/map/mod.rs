//! The controller's behaviour: pad events in, actions out. Pure and clock-free (the caller passes
//! the time in milliseconds), so tests can play any sequence.
//!
//! Four situations, checked in this order:
//! - paused (a game has focus, or the owner switched control off): only the pause chord works;
//! - Select held: windows, workspaces and layouts ([`table::with_select`]);
//! - walking the bar ([`table::bar`]);
//! - the on-screen keyboard is up ([`table::osk`]), else the desktop ([`table::normal`]).
//!
//! uqRadial's ring ([`radial`]) comes before all but the pause: while it is open it has every
//! button.
//!
//! Whatever a button started when it went down is what ends when it comes up, even if the
//! situation changed in between (Enter opened a window; its release is still Enter's).

pub mod action;
pub mod radial;
mod sticks;
pub mod table;

pub use action::{Action, Dir, Mouse, RadialDo, ShellEvent, mods};

use crate::pad::layout::ALL_BUTTONS;
use crate::pad::{Button, PadEvent, Stick};
use sticks::Sticks;
use table::BarStep;

/// Both stick buttons held this long switch controller control off or on.
pub const PAUSE_HOLD_MS: u64 = 700;
/// Select held this long on its own shows the button guide.
pub const GUIDE_HOLD_MS: u64 = 550;
/// A held direction on the on-screen keyboard or the bar repeats after this long, then this often.
const NAV_DELAY_MS: u64 = 380;
const NAV_REPEAT_MS: u64 = 110;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    /// Pointer speed, 1.0 is the default.
    pub pointer_speed: f32,
    pub scroll_speed: f32,
    /// How far a stick moves before it counts, 0..0.9 of its travel.
    pub deadzone: f32,
    /// Confirm with the east button (Nintendo's A).
    pub confirm_east: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            pointer_speed: 1.0,
            scroll_speed: 1.0,
            deadzone: 0.18,
            confirm_east: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct Mapper {
    pub tuning: Tuning,
    held: u32,
    /// What each held button will do when it comes up.
    releases: Vec<(Button, Action)>,
    /// Select was used with another button during this hold, so its release does nothing.
    select_used: bool,
    paused: bool,
    osk: bool,
    bar: bool,
    /// A shell panel (a popup, the Control Center) is open: the d-pad steps over what is in it.
    panel: bool,
    sticks: Sticks,
    /// The direction being held on the keyboard or bar, and when it repeats next.
    nav: Option<(Dir, u64)>,
    /// When both stick buttons went down, until the chord fires or one comes up.
    chord_since: Option<u64>,
    /// When Select went down, while it is held.
    select_since: Option<u64>,
    /// The button guide is showing (Select held on its own).
    guide: bool,
    radial: radial::RadialState,
}

impl Mapper {
    pub fn new(tuning: Tuning) -> Mapper {
        Mapper {
            tuning,
            ..Mapper::default()
        }
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn bar(&self) -> bool {
        self.bar
    }

    /// The shell says its on-screen keyboard opened or closed.
    pub fn set_osk(&mut self, open: bool) {
        self.osk = open;
        if !self.nav_mode() {
            self.nav = None;
        }
    }

    /// The shell ended the bar walk itself (nothing to walk, or a popup took over).
    pub fn set_bar(&mut self, active: bool) {
        self.bar = active;
        if !self.nav_mode() {
            self.nav = None;
        }
    }

    /// The shell says a panel it can walk opened, or the last one closed.
    pub fn set_panel(&mut self, open: bool) {
        self.panel = open;
        if !open && !self.nav_mode() {
            self.nav = None;
        }
    }

    /// Pause or resume. Pausing lets go of everything that was held.
    pub fn set_paused(&mut self, paused: bool, out: &mut Vec<Action>) {
        if paused == self.paused {
            return;
        }
        self.paused = paused;
        if paused {
            self.drop_held(out);
            if self.radial.open {
                self.set_radial(false);
                out.push(Action::Shell(ShellEvent::Radial(RadialDo::Close)));
            }
            if self.bar {
                self.bar = false;
                out.push(Action::Shell(ShellEvent::BarLeave));
            }
        }
    }

    /// A pad went away or control stopped: release what the buttons held.
    pub fn drop_held(&mut self, out: &mut Vec<Action>) {
        out.extend(self.releases.drain(..).map(|(_, a)| a));
        self.select_since = None;
        if self.guide {
            self.guide = false;
            out.push(Action::Shell(ShellEvent::Guide(false)));
        }
        self.held = 0;
        self.nav = None;
        self.chord_since = None;
        self.sticks = Sticks::default();
    }

    fn nav_mode(&self) -> bool {
        self.osk || self.bar
    }

    fn is_held(&self, b: Button) -> bool {
        self.held & b.bit() != 0
    }

    pub fn event(&mut self, ev: PadEvent, now: u64, out: &mut Vec<Action>) {
        match ev {
            PadEvent::Button(b, true) => self.press(b, now, out),
            PadEvent::Button(b, false) => self.lift(b, out),
            PadEvent::Stick(s, x, y) => self.stick(s, x, y, now, out),
        }
    }

    fn press(&mut self, raw: Button, now: u64, out: &mut Vec<Action>) {
        self.held |= raw.bit();
        if self.is_held(Button::L3) && self.is_held(Button::R3) && self.chord_since.is_none() {
            self.chord_since = Some(now);
        }
        if self.paused {
            return;
        }
        let b = table::positional(raw, self.tuning.confirm_east);
        if self.radial_press(raw, b, out) {
            return;
        }
        if raw == Button::Select {
            self.select_used = false;
            self.select_since = Some(now);
            return;
        }
        if self.is_held(Button::Select) {
            self.select_used = true;
            out.extend(table::with_select(b));
            return;
        }
        if self.bar && !self.bar_press(b, now, out) {
            return;
        }
        if self.nav_mode()
            && let Some(d) = table::dir_of(b)
        {
            self.nav_step(d, now, out);
            return;
        }
        if self.panel && !self.osk {
            if let Some(d) = table::dir_of(b) {
                self.nav_step(d, now, out);
                return;
            }
            if let Some(a) = table::panel(b) {
                self.start(raw, a, out);
                return;
            }
        }
        let action = if self.osk { table::osk(b) } else { None }.or_else(|| table::normal(b));
        if let Some(a) = action {
            self.start(raw, a, out);
        }
    }

    /// A button during the bar walk. True when the press should go on to the desktop's table.
    fn bar_press(&mut self, b: Button, now: u64, out: &mut Vec<Action>) -> bool {
        match table::bar(b) {
            BarStep::Stay(actions) => {
                out.extend(actions);
                if let Some(d) = table::dir_of(b).filter(|d| matches!(d, Dir::Left | Dir::Right)) {
                    self.nav_step(d, now, out);
                }
                false
            }
            BarStep::ActAndLeave(actions) => {
                // A click is a press and a release at once here: the walk ends with it.
                for a in actions {
                    let up = a.release();
                    out.push(a);
                    out.extend(up);
                }
                self.leave_bar(out);
                false
            }
            BarStep::Leave => {
                self.leave_bar(out);
                false
            }
            BarStep::LeaveAndPass => {
                self.leave_bar(out);
                true
            }
        }
    }

    fn leave_bar(&mut self, out: &mut Vec<Action>) {
        self.bar = false;
        self.nav = None;
        out.push(Action::Shell(ShellEvent::BarLeave));
    }

    fn start(&mut self, raw: Button, a: Action, out: &mut Vec<Action>) {
        if let Some(up) = a.release() {
            self.releases.push((raw, up));
        }
        out.push(a);
    }

    fn nav_step(&mut self, d: Dir, now: u64, out: &mut Vec<Action>) {
        self.nav = Some((d, now + NAV_DELAY_MS));
        out.push(self.nav_action(d));
    }

    fn nav_action(&self, d: Dir) -> Action {
        Action::Shell(if self.bar {
            ShellEvent::BarNav(d)
        } else if self.osk {
            ShellEvent::OskNav(d)
        } else {
            ShellEvent::PanelNav(d)
        })
    }

    fn lift(&mut self, raw: Button, out: &mut Vec<Action>) {
        self.held &= !raw.bit();
        if matches!(raw, Button::L3 | Button::R3) {
            self.chord_since = None;
        }
        self.radial_lift(raw, out);
        let mut i = 0;
        while i < self.releases.len() {
            if self.releases[i].0 == raw {
                out.push(self.releases.remove(i).1);
            } else {
                i += 1;
            }
        }
        if let Some((d, _)) = self.nav
            && table::dir_of(raw) == Some(d)
        {
            self.nav = None;
        }
        if raw == Button::Select {
            self.select_since = None;
            if self.guide {
                // Select was held to read the guide: letting go only hides it.
                self.guide = false;
                out.push(Action::Shell(ShellEvent::Guide(false)));
                return;
            }
        }
        // A tap of Select on its own starts the bar walk.
        if raw == Button::Select && !self.paused && !self.select_used {
            if self.bar {
                self.leave_bar(out);
            } else {
                self.bar = true;
                out.push(Action::Shell(ShellEvent::BarEnter));
            }
        }
    }

    fn stick(&mut self, s: Stick, x: f32, y: f32, now: u64, out: &mut Vec<Action>) {
        let flick = self.sticks.set(s, x, y, self.tuning.deadzone);
        if self.paused {
            return;
        }
        if self.radial.open {
            self.radial_stick(x, y, out);
            return;
        }
        if s != Stick::Left {
            return;
        }
        match flick {
            // With Select held a flick of the left stick moves the window that way.
            sticks::Flick::To(d) if self.is_held(Button::Select) => {
                self.select_used = true;
                out.push(Action::Hypr(action::lua::shift(d)));
            }
            sticks::Flick::To(d) if self.nav_mode() => {
                if !self.bar || matches!(d, Dir::Left | Dir::Right) {
                    self.nav_step(d, now, out);
                }
            }
            sticks::Flick::Centre => self.nav = None,
            _ => {}
        }
    }

    /// Whether [`tick`](Self::tick) has anything to do: a stick is off centre, a direction is
    /// held, or the pause chord is counting.
    pub fn wants_tick(&self) -> bool {
        self.chord_since.is_some()
            || self.nav.is_some()
            || (!self.paused && self.sticks.active())
            || self.guide_due().is_some()
    }

    /// Called every few milliseconds while [`wants_tick`](Self::wants_tick): `dt` is the time
    /// since the last call.
    pub fn tick(&mut self, now: u64, dt_ms: u64, out: &mut Vec<Action>) {
        if let Some(since) = self.chord_since
            && now.saturating_sub(since) >= PAUSE_HOLD_MS
        {
            // Once a hold: counting starts again only after a stick button comes up.
            self.chord_since = None;
            out.push(Action::TogglePause);
        }
        if self.paused {
            return;
        }
        if self.guide_due().is_some_and(|at| now >= at) {
            self.guide = true;
            out.push(Action::Shell(ShellEvent::Guide(true)));
        }
        if let Some((d, at)) = self.nav
            && now >= at
        {
            self.nav = Some((d, now + NAV_REPEAT_MS));
            out.push(self.nav_action(d));
        }
        if self.radial.open {
            return;
        }
        let dt = dt_ms.min(50) as f32 / 1000.0;
        if let Some((dx, dy)) = self.sticks.pointer(dt, self.tuning.pointer_speed) {
            out.push(Action::Motion { dx, dy });
        }
        // The left stick scrolls on the desktop; on the keyboard and the bar it steps instead.
        if !self.nav_mode()
            && !self.is_held(Button::Select)
            && let Some((dx, dy)) = self.sticks.scroll(dt, self.tuning.scroll_speed)
        {
            out.push(Action::Scroll { dx, dy });
        }
    }

    /// When the button guide shows, if Select is held on its own and the guide isn't up yet.
    fn guide_due(&self) -> Option<u64> {
        if self.paused || self.guide || self.select_used {
            return None;
        }
        self.select_since.map(|t| t + GUIDE_HOLD_MS)
    }

    /// Every button, for tests and `uqpad status`.
    pub fn held(&self) -> Vec<Button> {
        ALL_BUTTONS
            .into_iter()
            .filter(|b| self.is_held(*b))
            .collect()
    }
}
