//! Raw evdev events to pad events, the test feeder, and reading a stand-in pad.

use uqpad::feed;
use uqpad::pad::evdev::{Device, EVENT_SIZE, make_event, parse_event};
use uqpad::pad::layout::*;
use uqpad::pad::{Button, PadEvent, Stick};

fn decoder(q: Quirks) -> Decoder {
    Decoder::new(Decoder::default_ranges(), q)
}

fn feed_one(d: &mut Decoder, kind: u16, code: u16, value: i32) -> Vec<PadEvent> {
    let mut out = Vec::new();
    d.feed(kind, code, value, &mut out);
    out
}

#[test]
fn buttons_are_named_by_where_they_sit() {
    let mut d = decoder(Quirks::default());
    assert_eq!(
        feed_one(&mut d, EV_KEY, BTN_SOUTH, 1),
        [PadEvent::Button(Button::South, true)]
    );
    assert_eq!(
        feed_one(&mut d, EV_KEY, BTN_WEST, 1),
        [PadEvent::Button(Button::West, true)]
    );
    assert_eq!(
        feed_one(&mut d, EV_KEY, BTN_SOUTH, 0),
        [PadEvent::Button(Button::South, false)]
    );
    assert!(
        feed_one(&mut d, EV_KEY, 0x2ff, 1).is_empty(),
        "an unknown button is ignored"
    );
}

#[test]
fn an_xbox_pad_has_its_x_and_y_put_back() {
    let q = Quirks::detect("Microsoft X-Box One S pad", 0x045e);
    assert!(q.swap_north_west && !q.confirm_east);
    let mut d = decoder(q);
    // xpad reports the left face button (X) as BTN_NORTH.
    assert_eq!(
        feed_one(&mut d, EV_KEY, BTN_NORTH, 1),
        [PadEvent::Button(Button::West, true)]
    );
    assert_eq!(
        feed_one(&mut d, EV_KEY, BTN_WEST, 1),
        [PadEvent::Button(Button::North, true)]
    );
}

#[test]
fn brands_are_told_apart_by_name_or_vendor() {
    assert_eq!(
        Quirks::detect(
            "Sony Interactive Entertainment DualSense Wireless Controller",
            0x054c
        ),
        Quirks::default()
    );
    assert!(Quirks::detect("Nintendo Switch Pro Controller", 0x057e).confirm_east);
    assert!(!Quirks::detect("Nintendo Switch Pro Controller", 0x057e).swap_north_west);
    assert!(Quirks::detect("8BitDo Pro 2 (XInput)", 0x2dc8).swap_north_west);
}

#[test]
fn a_hat_dpad_becomes_four_buttons() {
    let mut d = decoder(Quirks::default());
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_HAT0X, -1),
        [PadEvent::Button(Button::Left, true)]
    );
    // Straight across to the other side: left comes up as right goes down.
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_HAT0X, 1),
        [
            PadEvent::Button(Button::Left, false),
            PadEvent::Button(Button::Right, true)
        ]
    );
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_HAT0X, 0),
        [PadEvent::Button(Button::Right, false)]
    );
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_HAT0Y, -1),
        [PadEvent::Button(Button::Up, true)]
    );
}

#[test]
fn a_trigger_that_is_an_axis_and_a_button_presses_once() {
    let mut d = decoder(Quirks::default());
    assert!(
        feed_one(&mut d, EV_ABS, ABS_RZ, 60).is_empty(),
        "a light squeeze is not a press"
    );
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_RZ, 200),
        [PadEvent::Button(Button::R2, true)]
    );
    assert!(
        feed_one(&mut d, EV_KEY, BTN_TR2, 1).is_empty(),
        "already down"
    );
    assert!(
        feed_one(&mut d, EV_ABS, ABS_RZ, 120).is_empty(),
        "between the two thresholds it stays down"
    );
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_RZ, 10),
        [PadEvent::Button(Button::R2, false)]
    );
}

#[test]
fn sticks_are_scaled_to_their_range() {
    let mut ranges = Decoder::default_ranges();
    // A PlayStation pad's sticks are 0..255.
    ranges[ABS_X as usize] = Range { min: 0, max: 255 };
    ranges[ABS_Y as usize] = Range { min: 0, max: 255 };
    let mut d = Decoder::new(ranges, Quirks::default());
    assert_eq!(
        feed_one(&mut d, EV_ABS, ABS_X, 255),
        [PadEvent::Stick(Stick::Left, 1.0, 0.0)]
    );
    match feed_one(&mut d, EV_ABS, ABS_Y, 0).as_slice() {
        [PadEvent::Stick(Stick::Left, x, y)] => assert!(*x == 1.0 && *y == -1.0),
        other => panic!("{other:?}"),
    }
    match feed_one(&mut d, EV_ABS, ABS_RX, 0).as_slice() {
        [PadEvent::Stick(Stick::Right, x, _)] => assert!(x.abs() < 0.001),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_pad_that_goes_away_lets_go_of_everything() {
    let mut d = decoder(Quirks::default());
    feed_one(&mut d, EV_KEY, BTN_SOUTH, 1);
    feed_one(&mut d, EV_ABS, ABS_RX, 32767);
    let mut out = Vec::new();
    d.release_all(&mut out);
    assert_eq!(
        out,
        [
            PadEvent::Button(Button::South, false),
            PadEvent::Stick(Stick::Right, 0.0, 0.0)
        ]
    );
    assert_eq!(d.down(), 0);
}

#[test]
fn a_raw_event_round_trips() {
    let ev = make_event(EV_ABS, ABS_RY, -1234);
    assert_eq!(ev.len(), EVENT_SIZE);
    assert_eq!(parse_event(&ev), (EV_ABS, ABS_RY, -1234));
}

#[test]
fn the_feeder_reads_its_script() {
    let (bytes, wait) = feed::line("press south").unwrap();
    assert_eq!(bytes.len(), EVENT_SIZE * 4, "down, sync, up, sync");
    assert_eq!(parse_event(&bytes[..EVENT_SIZE]), (EV_KEY, BTN_SOUTH, 1));
    assert!(wait.is_zero());
    let (bytes, _) = feed::line("stick right 1 -0.5").unwrap();
    assert_eq!(parse_event(&bytes[..EVENT_SIZE]), (EV_ABS, ABS_RX, 32767));
    assert_eq!(
        parse_event(&bytes[EVENT_SIZE..EVENT_SIZE * 2]),
        (EV_ABS, ABS_RY, -16383)
    );
    assert_eq!(feed::line("sleep 250").unwrap().1.as_millis(), 250);
    assert!(feed::line("# a note").unwrap().0.is_empty());
    assert!(feed::line("press nothing").is_err());
    assert!(feed::line("jump").is_err());
}

#[test]
fn a_stand_in_pad_is_read_even_when_an_event_arrives_in_two_halves() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("pad");
    let c = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
    // SAFETY: a valid NUL-terminated path.
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    let mut pad = Device::open_fake(&fifo).unwrap();
    let mut w = std::fs::OpenOptions::new().write(true).open(&fifo).unwrap();
    let ev = make_event(EV_KEY, BTN_START, 1);
    use std::io::Write;
    w.write_all(&ev[..10]).unwrap();
    let mut out = Vec::new();
    pad.read(&mut out).unwrap();
    assert!(out.is_empty());
    w.write_all(&ev[10..]).unwrap();
    pad.read(&mut out).unwrap();
    assert_eq!(out, [PadEvent::Button(Button::Start, true)]);
}
