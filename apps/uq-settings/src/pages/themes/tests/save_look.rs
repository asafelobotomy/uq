//! "Save my look as a theme" against the fake uqd.

use super::*;

#[tokio::test]
async fn saves_the_look_in_use_as_a_new_theme() {
    let mut state = State {
        theme: "gruvbox".into(),
        ..State::default()
    };
    state
        .set_section(
            "appearance",
            json!({"ui_font": "Noto Sans", "accent": "wallpaper"}),
        )
        .unwrap();
    state.set_section("look", json!({"rounding": 3})).unwrap();
    let r = fake_uqd::rig(state).await;
    let page = ThemesState::new(r.client.clone());
    let out = run(
        &page,
        Op::SaveLook {
            name: "My Gruvbox".into(),
            accent: "#20a090".into(),
        },
    )
    .await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["imported"]["id"], "user-my-gruvbox");
    assert_eq!(out.state["imported"]["name"], "My Gruvbox");
    let saved = r.themes.user.lock().unwrap();
    let t = &saved["user-my-gruvbox"];
    for v in [&t.dark, &t.light] {
        assert_eq!(v.fonts.ui, "Noto Sans");
        assert_eq!(v.ui.radius, 3);
    }
    assert_eq!(t.dark.colors.accent.hex(), "#20a090");
}

#[tokio::test]
async fn a_blank_name_is_refused() {
    let (_r, page, _d) = rig().await;
    let out = run(
        &page,
        Op::SaveLook {
            name: "   ".into(),
            accent: String::new(),
        },
    )
    .await;
    assert!(out.error.unwrap().contains("name"));
}
