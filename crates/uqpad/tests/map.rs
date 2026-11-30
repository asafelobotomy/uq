//! The controller's behaviour, played through the mapper with a clock of our own.

use uqpad::map::action::lua;
use uqpad::map::{Action, Dir, Mapper, Mouse, ShellEvent, Tuning, mods};
use uqpad::pad::{Button, PadEvent, Stick};

fn mapper() -> Mapper {
    Mapper::new(Tuning::default())
}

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

fn tap(m: &mut Mapper, b: Button, now: u64) -> Vec<Action> {
    let mut out = press(m, b, now);
    out.extend(lift(m, b, now + 30));
    out
}

fn stick(m: &mut Mapper, s: Stick, x: f32, y: f32, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.event(PadEvent::Stick(s, x, y), now, &mut out);
    out
}

fn tick(m: &mut Mapper, now: u64, dt: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.tick(now, dt, &mut out);
    out
}

#[test]
fn the_face_buttons_are_enter_and_escape_held_as_long_as_the_button() {
    let mut m = mapper();
    assert_eq!(
        press(&mut m, Button::South, 0),
        [Action::key("Return", true)]
    );
    assert_eq!(
        lift(&mut m, Button::South, 50),
        [Action::key("Return", false)]
    );
    assert_eq!(
        tap(&mut m, Button::East, 100),
        [Action::key("Escape", true), Action::key("Escape", false)]
    );
}

#[test]
fn the_dpad_is_the_arrow_keys_and_the_shoulders_are_tab() {
    let mut m = mapper();
    assert_eq!(press(&mut m, Button::Left, 0), [Action::key("Left", true)]);
    assert_eq!(lift(&mut m, Button::Left, 10), [Action::key("Left", false)]);
    assert_eq!(press(&mut m, Button::R1, 20), [Action::key("Tab", true)]);
    let back = Action::Key {
        key: "Tab",
        mods: mods::SHIFT,
        down: true,
    };
    assert_eq!(press(&mut m, Button::L1, 30), [back]);
}

#[test]
fn a_nintendo_pad_confirms_with_its_east_button() {
    let mut m = Mapper::new(Tuning {
        confirm_east: true,
        ..Tuning::default()
    });
    assert_eq!(
        press(&mut m, Button::East, 0),
        [Action::key("Return", true)]
    );
    assert_eq!(
        press(&mut m, Button::South, 0),
        [Action::key("Escape", true)]
    );
}

#[test]
fn the_triggers_click_and_hold_for_a_drag() {
    let mut m = mapper();
    assert_eq!(
        press(&mut m, Button::R2, 0),
        [Action::Click {
            button: Mouse::Left,
            down: true
        }]
    );
    assert_eq!(
        lift(&mut m, Button::R2, 500),
        [Action::Click {
            button: Mouse::Left,
            down: false
        }]
    );
    assert_eq!(
        press(&mut m, Button::L2, 600),
        [Action::Click {
            button: Mouse::Right,
            down: true
        }]
    );
}

#[test]
fn start_and_the_top_face_button_open_the_shell() {
    let mut m = mapper();
    assert_eq!(
        tap(&mut m, Button::Start, 0),
        [Action::Shell(ShellEvent::Surface("appmenu"))]
    );
    assert_eq!(
        tap(&mut m, Button::North, 0),
        [Action::Shell(ShellEvent::Surface("lookseedo"))]
    );
    assert_eq!(
        tap(&mut m, Button::West, 0),
        [Action::Shell(ShellEvent::OskToggle)]
    );
}

#[test]
fn select_held_turns_the_buttons_into_window_commands() {
    let mut m = mapper();
    assert!(press(&mut m, Button::Select, 0).is_empty());
    assert_eq!(
        press(&mut m, Button::Left, 10),
        [Action::Hypr(lua::FOCUS_LEFT)]
    );
    assert!(
        lift(&mut m, Button::Left, 20).is_empty(),
        "nothing was held down"
    );
    assert_eq!(tap(&mut m, Button::East, 30), [Action::Hypr(lua::CLOSE)]);
    assert_eq!(
        tap(&mut m, Button::R1, 40),
        [Action::Hypr(lua::WORKSPACE_NEXT)]
    );
    assert_eq!(
        tap(&mut m, Button::North, 50),
        [Action::Hypr(lua::NEXT_LAYOUT)]
    );
    // Used as a modifier, so letting go of it does not start the bar walk.
    assert!(lift(&mut m, Button::Select, 60).is_empty());
}

#[test]
fn select_and_a_flick_of_the_left_stick_move_the_window() {
    let mut m = mapper();
    press(&mut m, Button::Select, 0);
    assert_eq!(
        stick(&mut m, Stick::Left, 0.9, 0.0, 10),
        [Action::Hypr(lua::MOVE_RIGHT)]
    );
    assert!(
        stick(&mut m, Stick::Left, 1.0, 0.0, 20).is_empty(),
        "one move a flick"
    );
    stick(&mut m, Stick::Left, 0.0, 0.0, 30);
    assert_eq!(
        stick(&mut m, Stick::Left, 0.0, -0.9, 40),
        [Action::Hypr(lua::MOVE_UP)]
    );
    assert!(
        tick(&mut m, 50, 8).is_empty(),
        "no scrolling while Select is held"
    );
}

#[test]
fn a_tap_of_select_walks_the_bar_and_confirm_clicks_and_ends_it() {
    let mut m = mapper();
    assert_eq!(
        tap(&mut m, Button::Select, 0),
        [Action::Shell(ShellEvent::BarEnter)]
    );
    assert!(m.bar());
    assert_eq!(
        press(&mut m, Button::Right, 100),
        [Action::Shell(ShellEvent::BarNav(Dir::Right))]
    );
    lift(&mut m, Button::Right, 120);
    assert_eq!(press(&mut m, Button::Up, 130), [Action::Wheel(-1)]);
    lift(&mut m, Button::Up, 140);
    assert_eq!(
        press(&mut m, Button::South, 200),
        [
            Action::Click {
                button: Mouse::Left,
                down: true
            },
            Action::Click {
                button: Mouse::Left,
                down: false
            },
            Action::Shell(ShellEvent::BarLeave),
        ]
    );
    assert!(!m.bar());
    assert!(lift(&mut m, Button::South, 230).is_empty());
    // Back on the desktop: the d-pad is arrows again.
    assert_eq!(
        press(&mut m, Button::Down, 300),
        [Action::key("Down", true)]
    );
}

#[test]
fn back_or_a_second_tap_of_select_leaves_the_bar() {
    let mut m = mapper();
    tap(&mut m, Button::Select, 0);
    assert_eq!(
        press(&mut m, Button::East, 100),
        [Action::Shell(ShellEvent::BarLeave)]
    );
    lift(&mut m, Button::East, 110);
    tap(&mut m, Button::Select, 200);
    assert_eq!(
        tap(&mut m, Button::Select, 300),
        [Action::Shell(ShellEvent::BarLeave)]
    );
    assert!(!m.bar());
}

#[test]
fn another_button_leaves_the_bar_and_still_does_its_own_thing() {
    let mut m = mapper();
    tap(&mut m, Button::Select, 0);
    assert_eq!(
        press(&mut m, Button::Start, 100),
        [
            Action::Shell(ShellEvent::BarLeave),
            Action::Shell(ShellEvent::Surface("appmenu"))
        ]
    );
}

#[test]
fn the_on_screen_keyboard_takes_the_dpad_and_face_buttons() {
    let mut m = mapper();
    m.set_osk(true);
    assert_eq!(
        press(&mut m, Button::Right, 0),
        [Action::Shell(ShellEvent::OskNav(Dir::Right))]
    );
    lift(&mut m, Button::Right, 10);
    assert_eq!(
        press(&mut m, Button::South, 20),
        [Action::Shell(ShellEvent::OskPress(true))]
    );
    assert_eq!(
        lift(&mut m, Button::South, 60),
        [Action::Shell(ShellEvent::OskPress(false))]
    );
    assert_eq!(
        press(&mut m, Button::West, 70),
        [Action::key("BackSpace", true)]
    );
    assert_eq!(
        lift(&mut m, Button::West, 90),
        [Action::key("BackSpace", false)]
    );
    assert_eq!(
        press(&mut m, Button::L2, 100),
        [Action::Shell(ShellEvent::OskShift(true))]
    );
    assert_eq!(
        lift(&mut m, Button::L2, 105),
        [Action::Shell(ShellEvent::OskShift(false))]
    );
    assert_eq!(
        tap(&mut m, Button::East, 110),
        [Action::Shell(ShellEvent::OskClose)]
    );
    // The pointer still clicks, so a text box can be picked with the stick.
    assert_eq!(
        press(&mut m, Button::R2, 120),
        [Action::Click {
            button: Mouse::Left,
            down: true
        }]
    );
}

#[test]
fn a_held_direction_on_the_keyboard_repeats_after_a_pause() {
    let mut m = mapper();
    m.set_osk(true);
    press(&mut m, Button::Down, 0);
    assert!(m.wants_tick());
    assert!(tick(&mut m, 200, 8).is_empty());
    assert_eq!(
        tick(&mut m, 380, 8),
        [Action::Shell(ShellEvent::OskNav(Dir::Down))]
    );
    assert!(tick(&mut m, 400, 8).is_empty());
    assert_eq!(
        tick(&mut m, 490, 8),
        [Action::Shell(ShellEvent::OskNav(Dir::Down))]
    );
    lift(&mut m, Button::Down, 500);
    assert!(tick(&mut m, 900, 8).is_empty());
    assert!(!m.wants_tick());
}

#[test]
fn a_key_held_when_the_keyboard_closes_is_still_released() {
    let mut m = mapper();
    m.set_osk(true);
    press(&mut m, Button::West, 0);
    m.set_osk(false);
    assert_eq!(
        lift(&mut m, Button::West, 50),
        [Action::key("BackSpace", false)]
    );
}

#[test]
fn the_right_stick_moves_the_pointer_and_small_tilts_still_creep() {
    let mut m = mapper();
    assert!(stick(&mut m, Stick::Right, 0.1, 0.0, 0).is_empty());
    assert!(!m.wants_tick(), "inside the dead zone");
    stick(&mut m, Stick::Right, 1.0, 0.0, 0);
    assert!(m.wants_tick());
    match tick(&mut m, 8, 8).as_slice() {
        [Action::Motion { dx, dy }] => {
            assert!(*dx >= 10.0 && *dx <= 14.0 && *dy == 0.0, "{dx} {dy}")
        }
        other => panic!("{other:?}"),
    }
    // A gentle tilt moves less than a pixel a tick: it adds up instead of being dropped.
    stick(&mut m, Stick::Right, 0.3, 0.0, 16);
    let moved: f64 = (0..50)
        .flat_map(|i| tick(&mut m, 24 + i * 8, 8))
        .map(|a| {
            if let Action::Motion { dx, .. } = a {
                dx
            } else {
                0.0
            }
        })
        .sum();
    assert!((5.0..=30.0).contains(&moved), "{moved}");
}

#[test]
fn the_left_stick_scrolls_on_the_desktop() {
    let mut m = mapper();
    stick(&mut m, Stick::Left, 0.0, 1.0, 0);
    match tick(&mut m, 8, 8).as_slice() {
        [Action::Scroll { dx, dy }] => assert!(*dx == 0.0 && *dy > 2.0 && *dy < 5.0, "{dy}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn both_stick_buttons_held_pause_once() {
    let mut m = mapper();
    press(&mut m, Button::L3, 0);
    // R3 on its own is a middle click; with L3 it starts the chord too.
    press(&mut m, Button::R3, 100);
    assert!(tick(&mut m, 500, 8).is_empty());
    assert_eq!(tick(&mut m, 800, 8), [Action::TogglePause]);
    assert!(tick(&mut m, 1600, 8).is_empty(), "once a hold");
}

#[test]
fn paused_nothing_happens_but_the_chord() {
    let mut m = mapper();
    press(&mut m, Button::R2, 0);
    let mut out = Vec::new();
    m.set_paused(true, &mut out);
    assert_eq!(
        out,
        [Action::Click {
            button: Mouse::Left,
            down: false
        }],
        "pausing lets go"
    );
    assert!(tap(&mut m, Button::South, 10).is_empty());
    assert!(tap(&mut m, Button::Select, 20).is_empty());
    stick(&mut m, Stick::Right, 1.0, 0.0, 30);
    assert!(tick(&mut m, 40, 8).is_empty());
    press(&mut m, Button::L3, 100);
    press(&mut m, Button::R3, 100);
    assert_eq!(tick(&mut m, 900, 8), [Action::TogglePause]);
}

#[test]
fn losing_the_pad_releases_what_it_held() {
    let mut m = mapper();
    press(&mut m, Button::South, 0);
    press(&mut m, Button::R2, 0);
    let mut out = Vec::new();
    m.drop_held(&mut out);
    assert_eq!(
        out,
        [
            Action::key("Return", false),
            Action::Click {
                button: Mouse::Left,
                down: false
            }
        ]
    );
    assert!(m.held().is_empty());
}
