use super::super::super::Settings;
use super::{valid_day, valid_time};
use serde_json::json;

fn set(rule: serde_json::Value) -> Result<(), String> {
    let mut s = Settings::default();
    s.set_section("wallpaper", json!({"outputs": {"*": {"rules": [rule]}}}))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn times_and_days() {
    for ok in ["00:00", "23:59", "07:05"] {
        assert!(valid_time(ok), "{ok}");
    }
    for bad in ["24:00", "7:05", "07:60", "0705", "+1:00", "07:5x"] {
        assert!(!valid_time(bad), "{bad}");
    }
    for ok in ["01-01", "02-29", "12-31"] {
        assert!(valid_day(ok), "{ok}");
    }
    for bad in ["00-10", "13-01", "02-30", "04-31", "1-01", "01/01", "+1-01"] {
        assert!(!valid_day(bad), "{bad}");
    }
}

#[test]
fn a_rule_needs_a_condition_and_one_target() {
    assert!(set(json!({"image": "/a.jpg"})).is_err());
    assert!(set(json!({"state": "dark"})).is_err());
    assert!(set(json!({"state": "dark", "image": "/a.jpg", "folder": "/b"})).is_err());
    set(json!({"state": "dark", "image": "/a.jpg"})).unwrap();
    set(json!({"days": [6, 7], "folder": "/w/weekend"})).unwrap();
}

#[test]
fn ranges_need_both_ends_and_valid_values() {
    assert!(set(json!({"time_from": "07:00", "image": "/a.jpg"})).is_err());
    assert!(set(json!({"time_from": "07:00", "time_to": "07:00", "image": "/a.jpg"})).is_err());
    assert!(set(json!({"date_from": "12-01", "date_to": "13-01", "image": "/a.jpg"})).is_err());
    set(json!({"time_from": "21:00", "time_to": "06:00", "image": "/a.jpg"})).unwrap();
    set(json!({"date_from": "12-01", "date_to": "01-06", "folder": "/w"})).unwrap();
}

#[test]
fn bad_days_states_names_and_paths() {
    for bad in [json!([0]), json!([8]), json!([1, 1])] {
        assert!(set(json!({"days": bad, "image": "/a.jpg"})).is_err());
    }
    assert!(set(json!({"state": "raining", "image": "/a.jpg"})).is_err());
    assert!(set(json!({"state": "dnd", "image": "a.jpg"})).is_err());
    assert!(set(json!({"state": "dnd", "name": "a\nb", "image": "/a.jpg"})).is_err());
    assert!(set(json!({"state": "dnd", "name": "x".repeat(65), "image": "/a.jpg"})).is_err());
    assert!(set(json!({"state": "dnd", "bogus": 1, "image": "/a.jpg"})).is_err());
    set(json!({"state": "plugged", "name": "At the desk", "image": "/a.jpg"})).unwrap();
}

#[test]
fn rule_count_and_events() {
    let mut s = Settings::default();
    let many: Vec<_> = (0..33)
        .map(|_| json!({"state": "dark", "image": "/a.jpg"}))
        .collect();
    assert!(
        s.set_section("wallpaper", json!({"outputs": {"*": {"rules": many}}}))
            .is_err()
    );
    for bad in [json!(["reboot"]), json!(["wake", "wake"]), json!("wake")] {
        assert!(
            s.set_section("wallpaper", json!({"outputs": {"*": {"change_on": bad}}}))
                .is_err()
        );
    }
    s.set_section(
        "wallpaper",
        json!({"outputs": {"*": {"change_on": ["login", "wake", "lock"], "shuffle": true, "interval": 0}}}),
    )
    .unwrap();
    let e = &s.wallpaper.outputs["*"];
    assert!(e.shuffle);
    assert_eq!(e.interval, 0);
    assert_eq!(e.change_on, ["login", "wake", "lock"]);
}

#[test]
fn loading_drops_what_it_cannot_read() {
    let e: super::super::WallpaperEntry = serde_json::from_value(json!({
        "rules": [{"state": "dark", "image": "/a.jpg"}, {"state": 5}, "x"],
        "change_on": ["wake", "teleport", "wake"],
    }))
    .unwrap();
    assert_eq!(e.rules.len(), 1);
    assert_eq!(e.change_on, ["wake"]);
    let back = serde_json::to_value(&e).unwrap();
    assert!(back.get("shuffle").is_none());
    assert_eq!(
        back["rules"][0],
        json!({"state": "dark", "image": "/a.jpg"})
    );
}
