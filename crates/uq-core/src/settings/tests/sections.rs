use super::super::*;
use serde_json::json;

#[test]
fn section_round_trip() {
    let mut s = Settings::default();
    s.set_section(
        "appearance",
        json!({"cursor_theme": "Adwaita", "qt_style": "fusion"}),
    )
    .unwrap();
    s.set_section(
        "wallpaper",
        json!({"outputs": {"*": {"image": "/a.png", "fit": "tile"}}}),
    )
    .unwrap();
    let a = s.section("appearance").unwrap();
    assert_eq!(
        a,
        json!({"cursor_theme": "Adwaita", "qt_style": "fusion", "theme_apps": true,
            "accent": "theme", "font_antialias": true, "font_hinting": "slight",
            "font_subpixel": "none"})
    );
    let w = s.section("wallpaper").unwrap();
    let mut t = Settings::default();
    t.set_section("appearance", a).unwrap();
    t.set_section("wallpaper", w).unwrap();
    assert_eq!(t, s);
    assert_eq!(s.validated().0, s);
    assert!(renders_section("appearance") && !renders_section("wallpaper"));
    assert!(renders_section("look") && renders_section("layouts"));
    assert_eq!(
        SECTION_DOMAINS,
        [
            "appearance",
            "wallpaper",
            "look",
            "layouts",
            "shell",
            "monitors",
            "input",
            "rules",
            "env",
            "compat",
            "autostart",
            "keybinds",
            "integration_rules",
            "auto_profiles"
        ]
    );
    assert!(!renders_section("monitors") && renders_section("input"));
    assert!(renders_section("rules") && renders_section("env") && renders_section("compat"));
    assert!(!renders_section("autostart") && !renders_section("auto_profiles"));
    assert!(renders_section("keybinds"));
}

#[test]
fn unknown_domain_rejected() {
    let mut s = Settings::default();
    assert!(s.set_section("bogus", json!({})).is_err());
    assert!(s.section("bogus").is_err());
}

#[test]
fn invalid_section_leaves_settings_unchanged() {
    let mut s = Settings::default();
    s.set_section("appearance", json!({"ui_font": "Inter"}))
        .unwrap();
    let before = s.clone();
    assert!(
        s.set_section("appearance", json!({"ui_font": "Inter", "font_size": 5}))
            .is_err()
    );
    assert!(
        s.set_section("wallpaper", json!({"outputs": {"*": {"image": "x"}}}))
            .is_err()
    );
    assert_eq!(s, before);
}

#[test]
fn look_section_round_trip() {
    let mut s = Settings::default();
    s.set_section(
        "look",
        json!({"gaps_in": 4, "blur": true, "blur_passes": 2, "animation_speed": 1.5}),
    )
    .unwrap();
    let l = s.section("look").unwrap();
    assert_eq!(
        l,
        json!({"gaps_in": 4, "blur": true, "blur_passes": 2, "animation_speed": 1.5})
    );
    let mut t = Settings::default();
    t.set_section("look", l).unwrap();
    assert_eq!(t, s);
    assert_eq!(s.validated().0, s);
    // An empty write clears every override.
    s.set_section("look", json!({})).unwrap();
    assert_eq!(s.look, Look::default());
}

#[test]
fn unknown_look_field_rejected() {
    let mut s = Settings::default();
    s.set_section("look", json!({"gaps_in": 4})).unwrap();
    let before = s.clone();
    assert!(
        s.set_section("look", json!({"gaps_in": 5, "bogus": 1}))
            .is_err()
    );
    assert_eq!(s, before);
    let bad = Settings {
        look: Look {
            blur_passes: Some(9),
            ..Look::default()
        },
        pinned: vec!["a.desktop".into()],
        ..Settings::default()
    };
    let (fixed, errors) = bad.validated();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!((fixed.look, fixed.pinned), (Look::default(), bad.pinned));
}

#[test]
fn span_only_on_all_displays() {
    let mut s = Settings::default();
    s.set_section(
        "wallpaper",
        json!({"outputs": {"*": {"image": "/a.png", "fit": "span"}}}),
    )
    .unwrap();
    let e = s
        .set_section(
            "wallpaper",
            json!({"outputs": {"*": {"fit": "span"}, "DP-1": {"fit": "span"}}}),
        )
        .unwrap_err()
        .to_string();
    assert!(e.contains("Span works only for All displays"), "{e}");
    assert!(e.contains("wallpaper.outputs.DP-1.fit"), "{e}");
    // The refused write left the stored section alone.
    assert_eq!(s.wallpaper.outputs.len(), 1);
    // A made-up fit is still refused, and the message names span.
    let e = s
        .set_section("wallpaper", json!({"outputs": {"*": {"fit": "wide"}}}))
        .unwrap_err()
        .to_string();
    assert!(e.contains("span"), "{e}");
}

#[test]
fn span_round_trips() {
    let mut s = Settings::default();
    s.set_section(
        "wallpaper",
        json!({"outputs": {"*": {"image": "/a.png", "fit": "span"}}}),
    )
    .unwrap();
    assert_eq!(s.wallpaper.outputs["*"].fit, crate::settings::Fit::Span);
    let w = s.section("wallpaper").unwrap();
    assert_eq!(w["outputs"]["*"]["fit"], "span");
    let mut t = Settings::default();
    t.set_section("wallpaper", w).unwrap();
    assert_eq!(t, s);
}

#[test]
fn older_values_still_load() {
    use crate::settings::Fit;
    for (text, want) in [
        ("span", Fit::Span),
        ("tile", Fit::Tile),
        ("fit", Fit::Fit),
        ("center", Fit::Center),
        ("fill", Fit::Fill),
        ("from-a-newer-uqd", Fit::Fill),
    ] {
        let fit: Fit = serde_json::from_value(json!(text)).unwrap();
        assert_eq!(fit, want, "{text}");
    }
}
