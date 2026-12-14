//! uqRadial: the ring the left stick's click opens, and what goes on it.

use uqpad::map::radial::angle_of;
use uqpad::map::{Action, Mapper, RadialDo, ShellEvent, Tuning};
use uqpad::pad::{Button, PadEvent, Stick};
use uqpad::radial::{self, MAX_ITEMS};

fn ev(m: &mut Mapper, e: PadEvent, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.event(e, now, &mut out);
    out
}

fn press(m: &mut Mapper, b: Button, down: bool, now: u64) -> Vec<Action> {
    ev(m, PadEvent::Button(b, down), now)
}

fn r(d: RadialDo) -> Action {
    Action::Shell(ShellEvent::Radial(d))
}

#[test]
fn angles_run_clockwise_from_the_top() {
    assert_eq!(angle_of(0.0, -1.0), 0);
    assert_eq!(angle_of(1.0, 0.0), 90);
    assert_eq!(angle_of(0.0, 1.0), 180);
    assert_eq!(angle_of(-1.0, 0.0), 270);
    assert_eq!(angle_of(1.0, -1.0), 45);
    // A hair left of the top is 0, not 360.
    assert_eq!(angle_of(-0.001, -1.0), 0);
}

#[test]
fn hold_the_click_point_and_let_go_runs_the_item() {
    let mut m = Mapper::new(Tuning::default());
    assert_eq!(press(&mut m, Button::L3, true, 0), [r(RadialDo::Open)]);
    assert!(m.radial());
    // The right stick aims instead of moving the pointer.
    assert_eq!(
        ev(&mut m, PadEvent::Stick(Stick::Right, 0.9, 0.0), 10),
        [r(RadialDo::Aim(90))]
    );
    // The same angle again sends nothing.
    assert!(ev(&mut m, PadEvent::Stick(Stick::Right, 0.95, 0.01), 20).is_empty());
    let mut out = Vec::new();
    m.tick(30, 8, &mut out);
    assert!(out.is_empty(), "no pointer motion under the ring: {out:?}");
    assert_eq!(press(&mut m, Button::L3, false, 200), [r(RadialDo::Pick)]);
    assert!(!m.radial());
}

#[test]
fn a_tap_leaves_the_ring_open_for_the_dpad_and_a() {
    let mut m = Mapper::new(Tuning::default());
    press(&mut m, Button::L3, true, 0);
    assert!(press(&mut m, Button::L3, false, 80).is_empty());
    assert!(m.radial());
    assert_eq!(press(&mut m, Button::Up, true, 100), [r(RadialDo::Aim(0))]);
    assert_eq!(
        press(&mut m, Button::Right, true, 110),
        [r(RadialDo::Aim(45))]
    );
    assert_eq!(
        press(&mut m, Button::R1, true, 120),
        [r(RadialDo::Step(true))]
    );
    assert_eq!(
        press(&mut m, Button::L1, true, 130),
        [r(RadialDo::Step(false))]
    );
    // Other buttons do nothing behind the ring.
    assert!(press(&mut m, Button::Start, true, 140).is_empty());
    assert!(press(&mut m, Button::North, true, 150).is_empty());
    assert_eq!(press(&mut m, Button::South, true, 160), [r(RadialDo::Pick)]);
    assert!(!m.radial());
}

#[test]
fn b_or_another_click_closes_it_and_select_doesnt_walk_the_bar_after() {
    let mut m = Mapper::new(Tuning::default());
    press(&mut m, Button::L3, true, 0);
    press(&mut m, Button::L3, false, 50);
    assert_eq!(press(&mut m, Button::East, true, 60), [r(RadialDo::Close)]);

    press(&mut m, Button::L3, true, 100);
    press(&mut m, Button::L3, false, 150);
    assert!(press(&mut m, Button::Select, true, 160).is_empty());
    assert!(press(&mut m, Button::Select, false, 200).is_empty());
    assert!(!m.bar());
    assert_eq!(press(&mut m, Button::L3, true, 300), [r(RadialDo::Close)]);
}

#[test]
fn select_and_the_click_is_still_the_notification_centre() {
    let mut m = Mapper::new(Tuning::default());
    press(&mut m, Button::Select, true, 0);
    assert_eq!(
        press(&mut m, Button::L3, true, 10),
        [Action::Shell(ShellEvent::Surface("notifcentre"))]
    );
    assert!(!m.radial());
}

#[test]
fn the_pause_chord_closes_the_ring_and_still_pauses() {
    let mut m = Mapper::new(Tuning::default());
    press(&mut m, Button::L3, true, 0);
    assert_eq!(press(&mut m, Button::R3, true, 20), [r(RadialDo::Close)]);
    let mut out = Vec::new();
    m.tick(800, 8, &mut out);
    assert_eq!(out, [Action::TogglePause]);
}

#[test]
fn the_shell_can_open_and_close_it() {
    let mut m = Mapper::new(Tuning::default());
    m.set_radial(true);
    assert_eq!(
        press(&mut m, Button::Left, true, 0),
        [r(RadialDo::Aim(270))]
    );
    m.set_radial(false);
    assert!(!m.radial());
    // The d-pad is the arrow keys again.
    assert!(matches!(
        press(&mut m, Button::Down, true, 10)[..],
        [Action::Key { key: "Down", .. }]
    ));
}

#[test]
fn ring_items_are_checked_filled_in_and_capped() {
    let ring = radial::default_ring();
    let items = radial::items(&ring);
    assert_eq!(items.len(), 8);
    assert_eq!(items[0]["label"], "App menu");
    assert_eq!(items[0]["kind"], "shell");
    assert_eq!(items[0]["arg"], "appmenu");
    assert_eq!(items[3]["kind"], "exec");

    let mixed: Vec<String> = [
        "app:org.kde.dolphin.desktop",
        "cmd:/usr/bin/kyko --hold",
        "nope",
        "app:../x",
        "close",
        "close",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let items = radial::items(&mixed);
    assert_eq!(items.len(), 3, "{items:?}");
    assert_eq!(items[0]["kind"], "app");
    assert_eq!(items[0]["arg"], "org.kde.dolphin.desktop");
    assert_eq!(items[1]["label"], "kyko");
    assert_eq!(items[1]["arg"], "/usr/bin/kyko --hold");
    assert_eq!(items[2]["kind"], "window");

    let many: Vec<String> = radial::BUILTINS.iter().map(|b| b.id.to_string()).collect();
    assert_eq!(radial::items(&many).len(), MAX_ITEMS);
    assert!(radial::check("cmd:").is_err());
    assert!(radial::check("screenshot").is_ok());
}

#[test]
fn every_builtin_id_is_unique_and_the_default_ring_uses_real_ones() {
    let ids: Vec<&str> = radial::BUILTINS.iter().map(|b| b.id).collect();
    for (i, id) in ids.iter().enumerate() {
        assert!(!ids[i + 1..].contains(id), "{id} twice");
    }
    for id in radial::DEFAULT_RING {
        assert!(radial::builtin(id).is_some(), "{id}");
    }
}
