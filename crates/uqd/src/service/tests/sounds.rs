//! Event sounds: a `sounds.*` change writes uq-custom and points GTK and KDE at it.

use super::*;
use serde_json::json;

#[tokio::test]
async fn a_sound_change_writes_the_custom_theme_and_gsettings() {
    let mut r = rig();
    r.desktop
        .set_setting("sounds.pack", json!("retro"), Origin::Settings)
        .await
        .unwrap();
    let data = &r.desktop.paths().startup.data_home;
    let index = fs::read_to_string(data.join("sounds/uq-custom/index.theme")).unwrap();
    assert!(index.contains("Inherits=uq-retro,freedesktop"), "{index}");
    assert_eq!(
        r.sys
            .read("org.gnome.desktop.sound", "theme-name")
            .as_deref(),
        Some("uq-custom")
    );
    assert_eq!(
        r.sys
            .read("org.gnome.desktop.sound", "event-sounds")
            .as_deref(),
        Some("true")
    );
    let kde = uq_core::kdeglobals::conf_path(r.desktop.paths());
    assert!(
        fs::read_to_string(kde)
            .unwrap()
            .contains("[Sounds]\nTheme=uq-custom")
    );
    r.desktop
        .set_setting("sounds.enabled", json!(false), Origin::Settings)
        .await
        .unwrap();
    assert_eq!(
        r.sys
            .read("org.gnome.desktop.sound", "event-sounds")
            .as_deref(),
        Some("false")
    );
}

#[tokio::test]
async fn other_settings_leave_sounds_alone() {
    let mut r = rig();
    r.desktop
        .set_setting("night.enabled", json!(true), Origin::Settings)
        .await
        .unwrap();
    assert!(
        r.sys
            .read("org.gnome.desktop.sound", "theme-name")
            .is_none()
    );
}

#[tokio::test]
async fn kdeglobals_is_left_alone_when_other_apps_are_not_themed() {
    let mut r = rig();
    r.desktop.state.settings.appearance.theme_apps = false;
    r.desktop
        .set_setting("sounds.pack", json!("calm"), Origin::Settings)
        .await
        .unwrap();
    let kde = uq_core::kdeglobals::conf_path(r.desktop.paths());
    let text = fs::read_to_string(kde).unwrap_or_default();
    assert!(!text.contains("[Sounds]"), "{text}");
    let data = &r.desktop.paths().startup.data_home;
    assert!(data.join("sounds/uq-custom/index.theme").exists());
}

#[tokio::test]
async fn clear_voice_starts_and_stops_with_its_setting() {
    let mut r = rig();
    for on in [true, false] {
        r.desktop
            .set_setting("sounds.clear_voice", json!(on), Origin::Settings)
            .await
            .unwrap();
    }
    // Another sound setting leaves the microphone alone.
    r.desktop
        .set_setting("sounds.volume", json!(10), Origin::Settings)
        .await
        .unwrap();
    assert_eq!(*r.sys.clear_voice.lock().unwrap(), [true, false]);
}
