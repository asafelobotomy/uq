//! The on-screen keyboard coming up by itself when a text field takes the keyboard (`osk_auto`).

use uqpad::config::{Config, OskAuto};
use uqpad::hypr::Compositor;
use uqpad::im::Field;
use uqpad::ipc::Request;
use uqpad::map::Mouse;
use uqpad::pad::{Button, PadEvent};
use uqpad::server::{Core, PAD_RECENT_MS};
use uqpad::wl::Sink;

#[derive(Default)]
struct Quiet;

impl Sink for Quiet {
    fn key(&mut self, _: &str, _: u8, _: bool) {}
    fn text(&mut self, _: &str) {}
    fn click(&mut self, _: Mouse, _: bool) {}
    fn motion(&mut self, _: f64, _: f64) {}
    fn motion_to(&mut self, _: u32, _: u32, _: u32, _: u32) {}
    fn scroll(&mut self, _: f64, _: f64) {}
    fn wheel(&mut self, _: i32) {}
    fn release_all(&mut self) {}
}

impl Compositor for Quiet {
    fn eval(&mut self, _: &str) {}
}

fn core(auto: OskAuto) -> Core<Quiet, Quiet> {
    let config = Config {
        osk_auto: auto,
        ..Config::default()
    };
    let mut c = Core::new(Quiet, Quiet, config);
    c.set_pads(vec!["Xbox Wireless Controller".into()], false);
    c.outbox.clear();
    c
}

/// The automatic keyboard lines that reached the shell.
fn osk(c: &mut Core<Quiet, Quiet>) -> Vec<String> {
    std::mem::take(&mut c.outbox)
        .into_iter()
        .filter(|l| l.contains("auto-"))
        .collect()
}

fn use_pad(c: &mut Core<Quiet, Quiet>, now: u64) {
    c.pad(PadEvent::Button(Button::South, true), now);
    c.pad(PadEvent::Button(Button::South, false), now + 20);
}

const SHOW: &str = r#"{"do":"auto-show","ev":"osk"}"#;
const HIDE: &str = r#"{"do":"auto-hide","ev":"osk"}"#;

#[test]
fn a_text_field_brings_the_keyboard_up_while_a_controller_is_in_use() {
    let mut c = core(OskAuto::Pad);
    // No pad used yet: someone on a keyboard clicked into a field.
    c.text_field(Field::On { purpose: 0 }, 1_000);
    assert!(osk(&mut c).is_empty());
    c.text_field(Field::Off, 1_100);

    use_pad(&mut c, 2_000);
    c.text_field(Field::On { purpose: 0 }, 3_000);
    assert_eq!(osk(&mut c), [SHOW]);
    // The shell says it is up; the field lets go and it goes again.
    c.request(Request::Osk { open: true });
    c.text_field(Field::Off, 4_000);
    assert_eq!(osk(&mut c), [HIDE]);
}

#[test]
fn the_controller_counts_as_in_use_for_a_few_minutes() {
    let mut c = core(OskAuto::Pad);
    use_pad(&mut c, 0);
    c.text_field(Field::On { purpose: 0 }, PAD_RECENT_MS + 100);
    assert!(osk(&mut c).is_empty(), "long after the pad was put down");
}

#[test]
fn off_never_and_always_every_time() {
    let mut off = core(OskAuto::Off);
    use_pad(&mut off, 0);
    off.text_field(Field::On { purpose: 0 }, 100);
    assert!(osk(&mut off).is_empty());

    let mut always = core(OskAuto::Always);
    always.text_field(Field::On { purpose: 0 }, 100);
    assert_eq!(osk(&mut always), [SHOW]);
}

#[test]
fn a_terminal_or_a_keyboard_already_up_is_left_alone() {
    let mut c = core(OskAuto::Always);
    c.text_field(Field::On { purpose: 13 }, 100);
    assert!(osk(&mut c).is_empty(), "a terminal has its own keys");

    // Opened by hand: a field letting go doesn't take it away.
    c.request(Request::Osk { open: true });
    c.text_field(Field::On { purpose: 0 }, 200);
    c.text_field(Field::Off, 300);
    assert!(osk(&mut c).is_empty());
}

#[test]
fn closing_it_by_hand_forgets_it_came_by_itself() {
    let mut c = core(OskAuto::Always);
    c.text_field(Field::On { purpose: 0 }, 100);
    c.request(Request::Osk { open: true });
    c.request(Request::Osk { open: false });
    c.outbox.clear();
    c.text_field(Field::Off, 200);
    assert!(osk(&mut c).is_empty());
}
