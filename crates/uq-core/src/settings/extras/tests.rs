use super::*;
use serde_json::json;

fn set(s: &mut Settings, key: &str, v: Value) -> Result<(), SettingError> {
    s.apply(key, v)
}

#[test]
fn defaults_are_off() {
    let s = Settings::default();
    assert!(!s.night.enabled);
    assert_eq!(s.night.temperature, 4000);
    assert_eq!(s.night.schedule, NightSchedule::Sun);
    assert_eq!(s.a11y.zoom, 1.0);
    assert_eq!(s.a11y.color_filter, ColorFilter::Off);
    assert_eq!(s.pointer, PointerSettings::default());
    assert_eq!(s.idle.suspend_ac, None);
}

#[test]
fn every_extra_key_is_a_setting_key() {
    for k in EXTRA_KEYS {
        assert!(crate::settings::SETTING_KEYS.contains(&k), "{k}");
    }
}

#[test]
fn night_light_keys_apply_and_refuse_bad_values() {
    let mut s = Settings::default();
    set(&mut s, "night.enabled", json!(true)).unwrap();
    set(&mut s, "night.temperature", json!(3200)).unwrap();
    set(&mut s, "night.schedule", json!("custom")).unwrap();
    set(&mut s, "night.from", json!("21:30")).unwrap();
    set(&mut s, "night.to", json!("07:00")).unwrap();
    assert_eq!(
        s.night,
        NightLight {
            enabled: true,
            temperature: 3200,
            schedule: NightSchedule::Custom,
            from: "21:30".into(),
            to: "07:00".into(),
        }
    );
    for (key, bad) in [
        ("night.temperature", json!(900)),
        ("night.temperature", json!(6001)),
        ("night.temperature", json!("warm")),
        ("night.schedule", json!("dusk")),
        ("night.from", json!("9:30")),
        ("night.from", json!("24:00")),
        ("night.to", json!("07:00:00")),
        ("night.enabled", json!("yes")),
    ] {
        let before = s.clone();
        assert!(set(&mut s, key, bad.clone()).is_err(), "{key} = {bad}");
        assert_eq!(s, before, "{key} left unchanged");
    }
}

#[test]
fn accessibility_keys_apply_and_refuse_bad_values() {
    let mut s = Settings::default();
    set(&mut s, "a11y.zoom", json!(2.504)).unwrap();
    assert_eq!(s.a11y.zoom, 2.5);
    set(&mut s, "a11y.color_filter", json!("deuteranopia")).unwrap();
    assert_eq!(s.a11y.color_filter, ColorFilter::Deuteranopia);
    assert!(set(&mut s, "a11y.zoom", json!(0.5)).is_err());
    assert!(set(&mut s, "a11y.zoom", json!(9)).is_err());
    assert!(set(&mut s, "a11y.color_filter", json!("sepia")).is_err());
}

#[test]
fn pointer_keys_apply_and_refuse_bad_values() {
    let mut s = Settings::default();
    set(&mut s, "pointer.focus_follows", json!(true)).unwrap();
    set(&mut s, "pointer.hide_while_typing", json!(true)).unwrap();
    set(&mut s, "pointer.hide_after", json!(10)).unwrap();
    assert_eq!(s.pointer.hide_after, Some(10));
    set(&mut s, "pointer.hide_after", Value::Null).unwrap();
    assert_eq!(s.pointer.hide_after, None);
    assert!(set(&mut s, "pointer.hide_after", json!(0)).is_err());
    assert!(set(&mut s, "pointer.hide_after", json!(601)).is_err());
    assert!(s.pointer.focus_follows && s.pointer.hide_while_typing);
}

#[test]
fn suspend_while_plugged_in_comes_after_the_screen_stages() {
    let mut s = Settings::default();
    // Defaults: dim 240, lock 300, screen off 360.
    assert!(set(&mut s, "idle.suspend_ac", json!(360)).is_err());
    set(&mut s, "idle.suspend_ac", json!(1800)).unwrap();
    assert_eq!(s.idle.suspend_ac, Some(1800));
    assert!(set(&mut s, "idle.screen_off", json!(1800)).is_err());
    set(&mut s, "idle.suspend_ac", Value::Null).unwrap();
    assert_eq!(s.idle.suspend_ac, None);
}

#[test]
fn a_hand_edited_file_resets_only_the_bad_keys() {
    let mut s = Settings::default();
    s.night.enabled = true;
    s.night.temperature = 99;
    s.a11y.zoom = 3.0;
    s.pointer.hide_after = Some(9999);
    s.pointer.hide_while_typing = true;
    let (out, errors) = s.validated();
    assert_eq!(
        out.night,
        NightLight {
            enabled: true,
            ..NightLight::default()
        }
    );
    assert_eq!(out.a11y.zoom, 3.0);
    assert_eq!(
        out.pointer,
        PointerSettings {
            hide_while_typing: true,
            ..PointerSettings::default()
        }
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}

#[test]
fn filters_name_their_shader_files() {
    assert_eq!(ColorFilter::Off.shader(), None);
    assert_eq!(ColorFilter::Greyscale.shader(), Some("greyscale"));
    assert_eq!(
        serde_json::to_value(ColorFilter::Tritanopia).unwrap(),
        json!("tritanopia")
    );
}

#[test]
fn the_screen_keyboard_is_a_switch_that_leaves_hyprland_alone() {
    let mut s = Settings::default();
    assert!(!s.a11y.screen_keyboard);
    set(&mut s, "a11y.screen_keyboard", json!(true)).unwrap();
    assert!(s.a11y.screen_keyboard);
    assert!(set(&mut s, "a11y.screen_keyboard", json!("yes")).is_err());
    assert!(!crate::settings::renders_config("a11y.screen_keyboard"));
    assert!(crate::settings::renders_config("a11y.zoom"));
}

#[test]
fn monitors_are_turned_on_by_id_and_stay_a_short_plain_list() {
    let mut s = Settings::default();
    assert!(s.brightness.screens.is_empty() && s.brightness.linked);
    let two = json!(["DEL:U2723QE:A1", "GSM:LG:2", "DEL:U2723QE:A1"]);
    set(&mut s, "brightness.screens", two).unwrap();
    assert_eq!(s.brightness.screens, ["DEL:U2723QE:A1", "GSM:LG:2"]);
    for bad in [
        json!("x"),
        json!([""]),
        json!(["a\nb"]),
        json!([1]),
        json!(vec!["a"; 33]),
    ] {
        assert!(set(&mut s, "brightness.screens", bad).is_err());
    }
    set(&mut s, "brightness.linked", json!(false)).unwrap();
    assert!(!s.brightness.linked);
    assert!(!crate::settings::renders_config("brightness.screens"));
}
