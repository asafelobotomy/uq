//! Accent colours, day and night themes, and text drawing.

use super::*;
use serde_json::json;

fn accent_of(r: &Rig) -> String {
    let p = r.desktop.paths();
    let tokens: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(p.theme_dir.join("tokens.json")).unwrap())
            .unwrap();
    tokens["colors"]["accent"].as_str().unwrap().to_string()
}

async fn set_appearance(r: &mut Rig, patch: serde_json::Value) {
    let mut a = r
        .desktop
        .get_section("appearance")
        .map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap())
        .unwrap();
    for (k, v) in patch.as_object().unwrap() {
        a[k] = v.clone();
    }
    r.desktop
        .set_section("appearance", &a.to_string(), Origin::Settings)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_picked_accent_is_rendered_and_made_readable() {
    let mut r = rig();
    r.desktop
        .set_theme("graphite", Variant::Dark, Origin::Settings)
        .await
        .unwrap();
    let own = accent_of(&r);
    set_appearance(&mut r, json!({"accent": "#3584e4"})).await;
    assert_eq!(accent_of(&r), "#3584e4");
    // Navy can't be read on a dark background: it is lightened.
    set_appearance(&mut r, json!({"accent": "#101040"})).await;
    let fitted = accent_of(&r);
    assert_ne!(fitted, "#101040");
    set_appearance(&mut r, json!({"accent": "theme"})).await;
    assert_eq!(accent_of(&r), own);
}

#[tokio::test]
async fn wallpaper_colours_set_the_accent_only_when_chosen() {
    let mut r = rig();
    let own = accent_of_after_start(&mut r).await;
    let colours = ["#808080".to_string(), "#20a090".to_string()];
    r.desktop.set_wallpaper_colors(&colours).await.unwrap();
    assert_eq!(accent_of(&r), own, "theme's accent while not chosen");
    assert_eq!(
        r.desktop
            .state()
            .wallpaper_accent
            .map(|c| c.hex())
            .as_deref(),
        Some("#20a090")
    );
    set_appearance(&mut r, json!({"accent": "wallpaper"})).await;
    assert_eq!(accent_of(&r), "#20a090");
    // A grey picture keeps the theme's accent.
    r.desktop
        .set_wallpaper_colors(&["#777777".to_string()])
        .await
        .unwrap();
    assert_eq!(accent_of(&r), own);
    // Automatic: only the person's own choice is in the history.
    let journal = journal_of(&r);
    assert_eq!(journal.len(), 1, "{journal:?}");
    assert_eq!(journal[0].summary, "Accent colour: theme → wallpaper");
}

async fn accent_of_after_start(r: &mut Rig) -> String {
    r.desktop
        .set_theme("graphite", Variant::Dark, Origin::Settings)
        .await
        .unwrap();
    accent_of(r)
}

#[tokio::test]
async fn light_and_dark_go_to_the_day_and_night_themes() {
    let mut r = rig();
    r.desktop
        .set_theme("graphite", Variant::Dark, Origin::Settings)
        .await
        .unwrap();
    // Picking a night theme while dark switches to it at once.
    set_appearance(
        &mut r,
        json!({"day_theme": "matcha", "night_theme": "dracula"}),
    )
    .await;
    assert_eq!(r.desktop.get_theme(), ("dracula".into(), Variant::Dark));
    // The light/dark switch on the theme in use goes to the other side's theme.
    r.desktop
        .set_theme("dracula", Variant::Light, Origin::Shell)
        .await
        .unwrap();
    assert_eq!(r.desktop.get_theme(), ("matcha".into(), Variant::Light));
    // Any other theme picked by name is kept.
    r.desktop
        .set_theme("gruvbox", Variant::Light, Origin::Settings)
        .await
        .unwrap();
    assert_eq!(r.desktop.get_theme(), ("gruvbox".into(), Variant::Light));
    // A theme that isn't installed is passed over.
    set_appearance(&mut r, json!({"night_theme": "no-such-theme"})).await;
    r.desktop
        .set_theme("gruvbox", Variant::Dark, Origin::Shell)
        .await
        .unwrap();
    assert_eq!(r.desktop.get_theme(), ("gruvbox".into(), Variant::Dark));
}

#[tokio::test]
async fn the_schedule_switches_to_the_day_and_night_themes() {
    let mut r = rig();
    let at = |h| {
        jiff::ZonedDateTime::now()
            .date()
            .at(h, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::system())
            .unwrap()
    };
    set_appearance(
        &mut r,
        json!({"day_theme": "matcha", "night_theme": "dracula"}),
    )
    .await;
    let s = Schedule::Fixed {
        light_at: jiff::civil::time(7, 0, 0, 0),
        dark_at: jiff::civil::time(19, 0, 0, 0),
    };
    r.desktop
        .set_schedule_at(s, at(12), Origin::Settings)
        .await
        .unwrap();
    assert_eq!(r.desktop.get_theme(), ("matcha".into(), Variant::Light));
    assert!(r.desktop.tick_schedule_at(at(20)).await.unwrap());
    assert_eq!(r.desktop.get_theme(), ("dracula".into(), Variant::Dark));
}

fn gnome(r: &Rig, key: &str) -> Option<String> {
    r.sys
        .values
        .lock()
        .unwrap()
        .get(&("org.gnome.desktop.interface".to_string(), key.to_string()))
        .cloned()
}

#[tokio::test]
async fn text_drawing_reaches_fontconfig_and_gtk() {
    let mut r = rig();
    set_appearance(
        &mut r,
        json!({"font_hinting": "full", "font_subpixel": "bgr"}),
    )
    .await;
    let conf = uq_core::fontconfig::path(r.desktop.paths());
    let text = fs::read_to_string(&conf).unwrap();
    assert!(text.contains("<const>hintfull</const>") && text.contains("<const>bgr</const>"));
    assert_eq!(gnome(&r, "font-hinting").as_deref(), Some("full"));
    assert_eq!(gnome(&r, "font-antialiasing").as_deref(), Some("rgba"));
    assert_eq!(gnome(&r, "font-rgba-order").as_deref(), Some("bgr"));
    let kde = fs::read_to_string(uq_core::kdeglobals::conf_path(r.desktop.paths())).unwrap();
    assert!(
        kde.contains("XftHintStyle=hintfull") && kde.contains("XftSubPixel=bgr"),
        "{kde}"
    );
    // Back to the system's own drawing: uQ's file goes.
    set_appearance(
        &mut r,
        json!({"font_hinting": "slight", "font_subpixel": "none"}),
    )
    .await;
    assert!(!conf.exists());
    assert_eq!(gnome(&r, "font-antialiasing").as_deref(), Some("grayscale"));
}
