//! The home button's window switcher and the button guide shown while Select is held alone.

use uqpad::map::action::lua;
use uqpad::map::{Action, GUIDE_HOLD_MS, Mapper, ShellEvent, Tuning};
use uqpad::pad::{Button, PadEvent};

fn ev(m: &mut Mapper, b: Button, down: bool, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.event(PadEvent::Button(b, down), now, &mut out);
    out
}

fn tick(m: &mut Mapper, now: u64) -> Vec<Action> {
    let mut out = Vec::new();
    m.tick(now, 8, &mut out);
    out
}

#[test]
fn the_home_button_opens_the_window_switcher_and_start_the_app_menu() {
    let mut m = Mapper::new(Tuning::default());
    assert_eq!(
        ev(&mut m, Button::Guide, true, 0),
        [Action::Shell(ShellEvent::Surface("switcher"))]
    );
    assert!(ev(&mut m, Button::Guide, false, 30).is_empty());
    assert_eq!(
        ev(&mut m, Button::Start, true, 40),
        [Action::Shell(ShellEvent::Surface("appmenu"))]
    );
}

#[test]
fn select_held_alone_shows_the_guide_and_letting_go_hides_it_without_walking_the_bar() {
    let mut m = Mapper::new(Tuning::default());
    assert!(ev(&mut m, Button::Select, true, 0).is_empty());
    assert!(m.wants_tick());
    assert!(tick(&mut m, GUIDE_HOLD_MS - 1).is_empty());
    assert_eq!(
        tick(&mut m, GUIDE_HOLD_MS),
        [Action::Shell(ShellEvent::Guide(true))]
    );
    // Once only.
    assert!(tick(&mut m, GUIDE_HOLD_MS + 100).is_empty());
    // A chord still works while the guide shows.
    assert_eq!(
        ev(&mut m, Button::East, true, GUIDE_HOLD_MS + 200),
        [Action::Hypr(lua::CLOSE)]
    );
    ev(&mut m, Button::East, false, GUIDE_HOLD_MS + 230);
    assert_eq!(
        ev(&mut m, Button::Select, false, GUIDE_HOLD_MS + 300),
        [Action::Shell(ShellEvent::Guide(false))]
    );
    assert!(!m.bar());
}

#[test]
fn a_quick_tap_of_select_still_walks_the_bar_and_a_chord_never_shows_the_guide() {
    let mut m = Mapper::new(Tuning::default());
    ev(&mut m, Button::Select, true, 0);
    assert_eq!(
        ev(&mut m, Button::Select, false, 100),
        [Action::Shell(ShellEvent::BarEnter)]
    );
    ev(&mut m, Button::Select, true, 1000);
    ev(&mut m, Button::Select, false, 1050);
    // A chord pressed straight away: no guide however long Select stays down.
    ev(&mut m, Button::Select, true, 2000);
    ev(&mut m, Button::R1, true, 2050);
    assert!(tick(&mut m, 2000 + GUIDE_HOLD_MS * 3).is_empty());
}

#[test]
fn losing_the_pad_with_the_guide_up_hides_it() {
    let mut m = Mapper::new(Tuning::default());
    ev(&mut m, Button::Select, true, 0);
    tick(&mut m, GUIDE_HOLD_MS);
    let mut out = Vec::new();
    m.drop_held(&mut out);
    assert!(out.contains(&Action::Shell(ShellEvent::Guide(false))));
}

#[test]
fn steams_virtual_pad_is_left_alone_but_the_steam_deck_is_read() {
    use uqpad::pad::evdev::is_steam_virtual;
    assert!(is_steam_virtual(0x28de, 0x11ff));
    assert!(!is_steam_virtual(0x28de, 0x1205));
    assert!(!is_steam_virtual(0x045e, 0x028e));
}
