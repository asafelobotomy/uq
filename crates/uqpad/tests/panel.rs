//! A shell panel (a popup, the Control Center) is open: the d-pad steps over what is in it.

use uqpad::map::{Action, Dir, Mapper, Mouse, ShellEvent, Tuning};
use uqpad::pad::{Button, PadEvent};

fn press(m: &mut Mapper, b: Button, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.event(PadEvent::Button(b, true), now, &mut out);
    out
}

fn lift(m: &mut Mapper, b: Button, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.event(PadEvent::Button(b, false), now, &mut out);
    out
}

fn nav(d: Dir) -> Action {
    Action::Shell(ShellEvent::PanelNav(d))
}

fn click(down: bool) -> Action {
    Action::Click {
        button: Mouse::Left,
        down,
    }
}

#[test]
fn the_dpad_steps_through_a_panel_and_repeats_while_held() {
    let mut m = Mapper::new(Tuning::default());
    m.set_panel(true);
    assert_eq!(press(&mut m, Button::Down, 0), [nav(Dir::Down)]);
    let mut out = Vec::new();
    m.tick(200, 8, &mut out);
    assert!(out.is_empty(), "not yet: {out:?}");
    m.tick(400, 8, &mut out);
    assert_eq!(out, [nav(Dir::Down)]);
    assert!(lift(&mut m, Button::Down, 420).is_empty());
    assert!(!m.wants_tick());
    assert_eq!(press(&mut m, Button::Left, 500), [nav(Dir::Left)]);
}

#[test]
fn confirm_clicks_what_the_ring_is_on_and_back_is_still_escape() {
    let mut m = Mapper::new(Tuning::default());
    m.set_panel(true);
    assert_eq!(press(&mut m, Button::South, 0), [click(true)]);
    assert_eq!(lift(&mut m, Button::South, 40), [click(false)]);
    assert_eq!(
        press(&mut m, Button::East, 100),
        [Action::key("Escape", true)]
    );
}

#[test]
fn the_arrows_come_back_when_the_panel_closes() {
    let mut m = Mapper::new(Tuning::default());
    m.set_panel(true);
    press(&mut m, Button::Down, 0);
    m.set_panel(false);
    assert!(!m.wants_tick(), "the held step stopped with the panel");
    lift(&mut m, Button::Down, 10);
    assert_eq!(press(&mut m, Button::Down, 20), [Action::key("Down", true)]);
    assert_eq!(
        press(&mut m, Button::South, 30),
        [Action::key("Return", true)]
    );
}

#[test]
fn the_on_screen_keyboard_comes_first_over_a_panel() {
    let mut m = Mapper::new(Tuning::default());
    m.set_panel(true);
    m.set_osk(true);
    assert_eq!(
        press(&mut m, Button::Right, 0),
        [Action::Shell(ShellEvent::OskNav(Dir::Right))]
    );
    assert_eq!(
        press(&mut m, Button::South, 50),
        [Action::Shell(ShellEvent::OskPress(true))]
    );
}
