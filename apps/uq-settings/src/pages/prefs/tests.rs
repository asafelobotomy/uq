//! The plain-settings pages against the fake uqd.

use super::*;
use crate::pages::fake_uqd;
use crate::pages::runner::run;
use uq_core::state::State;

fn set(key: &str, value: Value) -> Op {
    Op::SetSetting {
        key: key.into(),
        value,
    }
}

#[tokio::test]
async fn reads_the_defaults() {
    let r = fake_uqd::rig(State::default()).await;
    let page = PrefsState::new(r.client.clone());
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["night"]["enabled"], false);
    assert_eq!(s["night"]["temperature"], 4000);
    assert_eq!(s["night"]["schedule"], "sun");
    assert_eq!(s["a11y"]["zoom"], 1.0);
    assert_eq!(s["a11y"]["color_filter"], "off");
    assert_eq!(s["pointer"]["focus_follows"], false);
    assert_eq!(s["pointer"]["hide_after"], Value::Null);
    assert_eq!(s["reduce_motion"], false);
    assert_eq!(s["has_location"], false);
    let keys = s["zoom_keys"].as_array().unwrap();
    assert_eq!(keys.len(), 3);
    assert_eq!(keys[0]["keys"], "Super + Ctrl + =");
}

#[tokio::test]
async fn writes_one_key_at_a_time() {
    let r = fake_uqd::rig(State::default()).await;
    let page = PrefsState::new(r.client.clone());
    for (key, value) in [
        ("night.enabled", json!(true)),
        ("night.temperature", json!(3200)),
        ("night.schedule", json!("custom")),
        ("night.from", json!("21:30")),
        ("a11y.zoom", json!(2.5)),
        ("a11y.color_filter", json!("greyscale")),
        ("a11y.screen_keyboard", json!(true)),
        ("pointer.focus_follows", json!(true)),
        ("pointer.hide_while_typing", json!(true)),
        ("pointer.hide_after", json!(5)),
        ("ui.reduce_motion", json!(true)),
    ] {
        let out = run(&page, set(key, value)).await;
        assert_eq!(out.error, None, "{key}");
    }
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(
        s["night"],
        json!({"enabled": true, "temperature": 3200, "schedule": "custom",
               "from": "21:30", "to": "06:00"})
    );
    assert_eq!(
        s["a11y"],
        json!({"zoom": 2.5, "color_filter": "greyscale", "screen_keyboard": true})
    );
    assert_eq!(
        s["pointer"],
        json!({"focus_follows": true, "hide_while_typing": true, "hide_after": 5})
    );
    assert_eq!(s["reduce_motion"], true);
    let out = run(&page, set("pointer.hide_after", Value::Null)).await;
    assert_eq!(out.error, None);
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["pointer"]["hide_after"], Value::Null);
}

#[tokio::test]
async fn refuses_other_keys_and_bad_values() {
    let r = fake_uqd::rig(State::default()).await;
    let page = PrefsState::new(r.client.clone());
    let e = run(&page, set("pinned", json!([]))).await.error.unwrap();
    assert!(e.contains("unknown setting"), "{e}");
    assert!(
        run(&page, set("a11y.zoom", json!(20)))
            .await
            .error
            .is_some()
    );
    let out = run(&page, set("night.temperature", json!(9000))).await;
    assert!(out.error.is_some());
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["a11y"]["zoom"], 1.0);
}

#[tokio::test]
async fn monitors_are_looked_for_only_when_asked() {
    let r = fake_uqd::rig(State::default()).await;
    let d = tempfile::tempdir().unwrap();
    let mut page = PrefsState::new(r.client.clone());
    page.uqctl = d.path().join("uqctl");
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["screens"], Value::Null);
    assert_eq!(s["brightness"], json!({"screens": [], "linked": true}));
    // Without the program: an error, and still nothing found.
    let out = run(&page, Op::FindScreens).await;
    assert!(out.error.is_some());
    assert_eq!(out.state["screens"], Value::Null);
    let script = "#!/bin/sh\necho '{\"tool\": true, \"screens\": [{\"id\": \"a\"}]}'\n";
    let ok = std::process::Command::new("sh")
        .args([
            "-c",
            r#"printf %s "$1" >"$2" && chmod +x "$2""#,
            "sh",
            script,
        ])
        .arg(&page.uqctl)
        .status()
        .unwrap()
        .success();
    assert!(ok);
    let out = run(&page, Op::FindScreens).await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["screens"]["screens"][0]["id"], "a");
    let out = run(&page, set("brightness.screens", json!(["a"]))).await;
    assert_eq!(out.state["brightness"]["screens"], json!(["a"]));
}
