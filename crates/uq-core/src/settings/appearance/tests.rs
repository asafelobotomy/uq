use super::super::Settings;
use super::*;
use serde_json::json;

#[test]
fn defaults_are_unset_and_uqs_qt_style() {
    let a = Appearance::default();
    assert_eq!(
        (
            a.ui_font,
            a.mono_font,
            a.font_size,
            a.cursor_theme,
            a.cursor_size,
            a.icon_theme
        ),
        (None, None, None, None, None, None)
    );
    assert_eq!(a.qt_style, QtStyle::Uq);
    assert!(a.theme_apps);
    let a: Appearance = serde_json::from_value(json!({})).unwrap();
    assert_eq!(a, Appearance::default());
}

#[test]
fn kvantum_settings_load_as_uqs_style() {
    for old in [
        json!({"kvantum": false}),
        json!({"kvantum": true, "qt_style": "kvantum"}),
    ] {
        let a: Appearance = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(a, Appearance::default(), "{old}");
    }
    let mut s = Settings::default();
    assert!(
        s.set_section("appearance", json!({"kvantum": true}))
            .is_err()
    );
}

#[test]
fn qt_style_names_a_known_style() {
    let mut s = Settings::default();
    s.set_section("appearance", json!({"qt_style": "fusion"}))
        .unwrap();
    assert_eq!(s.appearance.qt_style, QtStyle::Fusion);
    assert!(
        s.set_section("appearance", json!({"qt_style": "breeze"}))
            .is_err()
    );
    assert_eq!(s.appearance.qt_style, QtStyle::Fusion);
}

#[test]
fn rejects_bad_names() {
    let mut s = Settings::default();
    for bad in ["..", ".", "", "a/b", "caf\u{e9}", "x\ny", &"a".repeat(65)] {
        assert!(
            s.set_section("appearance", json!({"cursor_theme": bad}))
                .is_err(),
            "{bad:?}"
        );
        assert!(
            s.set_section("appearance", json!({"icon_theme": bad}))
                .is_err(),
            "{bad:?}"
        );
    }
    assert!(
        s.set_section("appearance", json!({"ui_font": "Inter\nX"}))
            .is_err()
    );
    assert!(s.set_section("appearance", json!({"ui_font": ""})).is_err());
    assert!(
        s.set_section("appearance", json!({"mono_font": "a".repeat(101)}))
            .is_err()
    );
    assert!(s.set_section("appearance", json!({"bogus": 1})).is_err());
    s.set_section(
        "appearance",
        json!({"cursor_theme": "Bibata-Modern_Ice+1.x", "ui_font": "Noto Sans CJK"}),
    )
    .unwrap();
    assert_eq!(
        s.appearance.cursor_theme.as_deref(),
        Some("Bibata-Modern_Ice+1.x")
    );
}

#[test]
fn font_and_cursor_ranges() {
    let mut s = Settings::default();
    for (key, bad) in [
        ("font_size", 5),
        ("font_size", 33),
        ("cursor_size", 15),
        ("cursor_size", 97),
    ] {
        assert!(
            s.set_section("appearance", json!({ key: bad })).is_err(),
            "{key} {bad}"
        );
    }
    assert!(
        s.set_section("appearance", json!({"font_size": 300}))
            .is_err()
    );
    assert!(
        s.set_section("appearance", json!({"font_size": -1}))
            .is_err()
    );
    s.set_section("appearance", json!({"font_size": 6, "cursor_size": 96}))
        .unwrap();
    s.set_section("appearance", json!({"font_size": 32, "cursor_size": 16}))
        .unwrap();
    assert_eq!(
        (s.appearance.font_size, s.appearance.cursor_size),
        (Some(32), Some(16))
    );
}
