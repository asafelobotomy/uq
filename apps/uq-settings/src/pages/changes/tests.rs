//! The changed-settings marks against the fake uqd.

use super::*;
use crate::pages::fake_uqd;
use crate::pages::runner::run;

fn ids(state: &Value) -> Vec<&str> {
    let mut v: Vec<&str> = state["changed"]
        .as_object()
        .expect("changed is an object")
        .keys()
        .map(String::as_str)
        .collect();
    v.sort_unstable();
    v
}

fn set(key: &str, v: Value) -> State {
    let mut s = State::default();
    s.settings.apply(key, v).unwrap();
    s
}

/// A state with one field of one section changed.
fn patched(domain: &str, path: &str, v: Value) -> State {
    let mut s = State::default();
    let mut section = s.section(domain).unwrap();
    let mut spot = &mut section;
    for part in path.split('.') {
        spot = &mut spot[part];
    }
    *spot = v;
    s.set_section(domain, section).unwrap();
    s
}

#[tokio::test]
async fn a_new_user_has_changed_nothing() {
    let r = fake_uqd::rig(State::default()).await;
    let page = ChangesState::new(r.client.clone());
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(ids(&s), Vec::<&str>::new());
    assert_eq!(s["pages"], json!([]));
    assert_eq!(s["highlight"], true);
}

/// A row that isn't searchable, or a key that uqd doesn't have, would never be marked.
#[test]
fn every_row_is_registered_and_every_key_is_real() {
    let registered: Vec<&str> = registry::core_pages()
        .iter()
        .flat_map(|p| p.settings.iter().map(|s| s.id))
        .collect();
    for (i, row) in ROWS.iter().enumerate() {
        assert!(registered.contains(&row.id), "{} is in no page", row.id);
        assert!(!row.keys.is_empty());
        assert!(ROWS[..i].iter().all(|r| r.id != row.id), "{} twice", row.id);
        for key in row.keys {
            let known = SETTING_KEYS.contains(key)
                || ["theme", "variant", "schedule"].contains(key)
                || key
                    .split_once('.')
                    .is_some_and(|(d, _)| SECTION_DOMAINS.contains(&d));
            assert!(known, "{key}");
        }
    }
}

/// uqd refuses a field it doesn't know by name, so a typo in the table shows here.
#[test]
fn every_section_key_is_one_uqd_knows() {
    for key in ROWS.iter().flat_map(|r| r.keys) {
        let Some((domain, path)) = key.split_once('.') else {
            continue;
        };
        if SETTING_KEYS.contains(key) || !SECTION_DOMAINS.contains(&domain) {
            continue;
        }
        let mut s = State::default();
        let mut section = s.section(domain).unwrap();
        let mut spot = &mut section;
        for part in path.split('.') {
            if spot.is_null() {
                *spot = json!({});
            }
            spot = &mut spot[part];
        }
        *spot = json!({"no such thing": 1});
        let error = s.set_section(domain, section).unwrap_err().to_string();
        let field = path.rsplit('.').next().unwrap();
        assert!(
            !error.contains(&format!("unknown field {field:?}")),
            "{key}: {error}"
        );
        assert!(
            !error.contains(&format!("unknown field `{field}`")),
            "{key}: {error}"
        );
    }
}

#[tokio::test]
async fn a_change_is_marked_with_its_default_and_goes_back() {
    let theme_value = ("theme", "Graphite");
    let cases: Vec<(State, &str, &str, &str)> = vec![
        (
            set("idle.lock", json!(330)),
            "idle-lock",
            "5 minutes",
            "shell",
        ),
        (
            set("idle.suspend_ac", json!(600)),
            "idle-suspend-ac",
            "Never",
            "shell",
        ),
        (
            set("night.enabled", json!(true)),
            "night-light",
            "Off",
            "displays",
        ),
        (
            set("sounds.volume", json!(20)),
            "sound-loudness",
            "70%",
            "sound",
        ),
        (
            set("sounds.groups", json!({"windows": true})),
            "sound-what-plays",
            "",
            "sound",
        ),
        (
            set("mouse.natural_scroll", json!(true)),
            "mouse-natural-scroll",
            "Off",
            "input",
        ),
        (set("pinned", json!(["firefox"])), "pins", "", "shell"),
        (
            patched("look", "gaps_in", json!(9)),
            "gaps-inner",
            "The theme's",
            "look",
        ),
        (patched("look", "blur", json!(false)), "blur", "On", "look"),
        (
            patched("layouts", "master", json!({"mfact": 0.7})),
            "master-options",
            "",
            "look",
        ),
        (
            patched("layouts", "default", json!("master")),
            "default-layout",
            "Dwindle",
            "look",
        ),
        (
            patched("shell", "clock_24h", json!(false)),
            "datetime-clock-24h",
            "On",
            "datetime",
        ),
        (
            patched("shell", "terminal", json!("foot.desktop")),
            "default-terminal",
            "",
            "default-apps",
        ),
        (
            patched("shell", "bar.options.clock.style", json!("flip")),
            "datetime-clock-style",
            "Digital",
            "datetime",
        ),
        (
            patched("input", "touchpad", json!({"tap_to_click": false})),
            "tap-to-click",
            "",
            "input",
        ),
        (
            patched(
                "compat",
                "steam_scale",
                json!(!State::default().compat.steam_scale),
            ),
            "steam-scale",
            "",
            "apps-scaling",
        ),
        (
            patched("autostart", "retry", json!(true)),
            "start-retry",
            "Off",
            "startup",
        ),
        (
            patched("appearance", "font_size", json!(14)),
            "font-size",
            "The theme's",
            "appearance",
        ),
        (
            State {
                theme: "forest".into(),
                ..State::default()
            },
            theme_value.0,
            theme_value.1,
            "appearance",
        ),
    ];
    for (state, id, text, on_page) in cases {
        let r = fake_uqd::rig(state).await;
        let page = ChangesState::new(r.client.clone());
        let s = run(&page, Op::Refresh).await.state;
        assert_eq!(ids(&s), [id]);
        if id != "steam-scale" {
            assert_eq!(s["changed"][id], text, "{id}");
        }
        assert_eq!(s["pages"], json!([on_page]), "{id}");

        let out = run(&page, Op::Reset { id: id.into() }).await;
        assert_eq!(out.error, None, "{id}");
        assert_eq!(ids(&out.state), Vec::<&str>::new(), "{id}");
        // Nothing else moved.
        assert_eq!(*r.state.lock().unwrap(), State::default(), "{id}");
    }
}

#[tokio::test]
async fn one_setting_shown_on_two_pages_marks_both() {
    let r = fake_uqd::rig(set("ui.reduce_motion", json!(true))).await;
    let page = ChangesState::new(r.client.clone());
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(ids(&s), ["a11y-reduce-motion", "reduce-motion"]);
    assert_eq!(s["pages"], json!(["look", "accessibility"]));
}

/// Unticking "Use default" and leaving the value alone changes nothing the person can see.
#[test]
fn choosing_the_default_by_hand_is_not_a_change() {
    let mut now = defaults();
    now["look"]["blur"] = json!(true);
    now["layouts"]["default"] = json!("dwindle");
    now["look"]["animation_speed"] = json!(1);
    assert_eq!(changes(&now)["changed"], json!({}));
}

#[test]
fn a_schedule_owns_light_and_dark() {
    let mut now = defaults();
    now["variant"] = json!("light");
    assert!(changes(&now)["changed"].get("variant").is_some());
    now["schedule"] = json!({"mode": "sun", "lat": 1.0, "lon": 2.0});
    let c = changes(&now);
    assert!(c["changed"].get("variant").is_none());
    assert!(c["changed"].get("schedule").is_some());
}

#[tokio::test]
async fn the_highlight_can_be_turned_off() {
    let r = fake_uqd::rig(State::default()).await;
    let page = ChangesState::new(r.client.clone());
    let out = run(&page, Op::SetHighlight { on: false }).await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["highlight"], false);
    // The switch itself isn't one of the settings it marks.
    assert_eq!(ids(&out.state), Vec::<&str>::new());
    let out = run(&page, Op::Reset { id: "nope".into() }).await;
    assert!(out.error.unwrap().contains("unknown setting"));
}
