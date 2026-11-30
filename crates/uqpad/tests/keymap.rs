//! The two keymaps: the compiled US layout and the one written for other characters.

use uqpad::keymap::{ExtraKeys, UsKeymap};
use uqpad::map::mods;

#[test]
fn the_us_layout_has_the_usual_evdev_codes() {
    let Some(km) = UsKeymap::compile() else {
        eprintln!("skipped: xkeyboard-config is not installed");
        return;
    };
    // KEY_A is 30, KEY_ENTER 28, KEY_ESC 1 (linux/input-event-codes.h).
    let a = km.by_name("a").unwrap();
    assert_eq!((a.code, a.shift), (30, false));
    let big = km.by_name("A").unwrap();
    assert_eq!((big.code, big.shift), (30, true));
    assert_eq!(
        km.by_name("Return").unwrap().code,
        28,
        "the main Enter, not the keypad's"
    );
    assert_eq!(km.by_name("Escape").unwrap().code, 1);
    assert_eq!(km.by_name("space").unwrap().code, 57);
    let q = km.by_name("?").unwrap();
    assert_eq!((q.code, q.shift), (53, true));
    assert!(km.by_name("£").is_none() && km.by_char('é').is_none());
    assert_eq!(km.by_char('\n').unwrap().code, 28);
    assert!(km.shift != 0 && km.ctrl != 0 && km.alt != 0 && km.logo != 0);
    assert_eq!(km.mask(mods::SHIFT | mods::CTRL), km.shift | km.ctrl);
    assert_eq!(km.modifier_of("Shift_L"), km.shift);
    assert_eq!(km.modifier_of("a"), 0);
    assert!(km.text.contains("xkb_keymap"));
}

#[test]
fn other_characters_get_a_key_each_and_keep_it() {
    let mut extra = ExtraKeys::default();
    assert_eq!(extra.code_for('£'), (1, true));
    assert_eq!(extra.code_for('é'), (2, true));
    assert_eq!(
        extra.code_for('£'),
        (1, false),
        "typed before: same key, no new keymap"
    );
    assert_eq!(extra.code_for('😀'), (3, true));
    let text = extra.text();
    assert!(
        text.contains("<K1> = 9;") && text.contains("<K3> = 11;"),
        "{text}"
    );
    assert!(
        text.contains("key <K1> { [ 0x000000a3 ] };"),
        "Latin-1 keysyms are the code point: {text}"
    );
    assert!(text.contains("key <K2> { [ 0x000000e9 ] };"), "{text}");
    assert!(
        text.contains("key <K3> { [ 0x0101f600 ] };"),
        "the rest are Unicode keysyms: {text}"
    );
}

#[test]
fn the_written_keymap_compiles() {
    use xkbcommon::xkb;
    let mut extra = ExtraKeys::default();
    for c in "£é€😀ß".chars() {
        extra.code_for(c);
    }
    let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    if xkb::Keymap::new_from_names(&ctx, "", "", "us", "", None, xkb::KEYMAP_COMPILE_NO_FLAGS)
        .is_none()
    {
        eprintln!("skipped: xkeyboard-config is not installed");
        return;
    }
    let km = xkb::Keymap::new_from_string(
        &ctx,
        extra.text(),
        xkb::KEYMAP_FORMAT_TEXT_V1,
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )
    .expect("the keymap uqpad writes must compile");
    let syms = km.key_get_syms_by_level(11u32.into(), 0, 0);
    assert_eq!(syms.len(), 1);
    assert_eq!(xkb::keysym_to_utf32(syms[0]), '€' as u32);
}
