//! Settings › Sound › Sounds against the fake uqd, with sound themes in a temporary folder.

use super::*;
use crate::pages::fake_uqd;
use crate::pages::runner::run;
use uq_core::state::State;

/// A `uq` pack with two sounds and a `uq-retro` pack with one.
fn themes() -> (tempfile::TempDir, Themes) {
    let dir = tempfile::tempdir().unwrap();
    for (theme, names) in [
        ("uq", &["message-new-instant", "screen-capture"][..]),
        ("uq-retro", &["message-new-instant"][..]),
    ] {
        let stereo = dir.path().join(theme).join("stereo");
        std::fs::create_dir_all(&stereo).unwrap();
        std::fs::write(
            dir.path().join(theme).join("index.theme"),
            "[Sound Theme]\n",
        )
        .unwrap();
        for n in names {
            std::fs::write(stereo.join(format!("{n}.oga")), b"x").unwrap();
        }
    }
    let t = Themes::new(vec![dir.path().to_path_buf()]);
    (dir, t)
}

fn event<'a>(s: &'a Value, name: &str) -> &'a Value {
    s["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == name)
        .unwrap()
}

#[tokio::test]
async fn reads_the_defaults() {
    let r = fake_uqd::rig(State::default()).await;
    let (_dir, t) = themes();
    let page = SoundsState::with_themes(r.client.clone(), t);
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["enabled"], true);
    assert_eq!(s["pack"], "uq");
    assert_eq!(s["volume"], 70);
    let packs = s["packs"].as_array().unwrap();
    assert_eq!(packs[0]["installed"], true);
    assert_eq!(packs[1]["id"], "chime");
    assert_eq!(packs[1]["installed"], false);
    assert_eq!(s["groups"].as_array().unwrap().len(), 9);
    let msg = event(&s, "message-new-instant");
    assert_eq!(msg["choice"], "pack");
    assert!(
        msg["file"]
            .as_str()
            .unwrap()
            .ends_with("uq/stereo/message-new-instant.oga")
    );
    assert_eq!(msg["heard"], true);
}

#[tokio::test]
async fn writes_pack_volume_groups_and_events() {
    let r = fake_uqd::rig(State::default()).await;
    let (_dir, t) = themes();
    let page = SoundsState::with_themes(r.client.clone(), t);
    for op in [
        Op::SetSetting {
            key: "sounds.pack".into(),
            value: json!("retro"),
        },
        Op::SetSetting {
            key: "sounds.volume".into(),
            value: json!(40),
        },
        Op::SetSetting {
            key: "sounds.clear_voice".into(),
            value: json!(true),
        },
        Op::SetGroup {
            id: "windows".into(),
            on: true,
        },
        Op::SetEvent {
            name: "screen-capture".into(),
            choice: "pack:uq".into(),
        },
        Op::SetEvent {
            name: "message-new-instant".into(),
            choice: "none".into(),
        },
    ] {
        let out = run(&page, op).await;
        assert_eq!(out.error, None);
    }
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(s["pack"], "retro");
    assert_eq!(s["volume"], 40);
    assert_eq!(s["clear_voice"], true);
    let windows = s["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == "windows")
        .unwrap();
    assert_eq!(windows["on"], true);
    assert_eq!(event(&s, "screen-capture")["choice"], "pack:uq");
    assert!(
        event(&s, "screen-capture")["file"]
            .as_str()
            .unwrap()
            .contains("/uq/stereo/")
    );
    assert_eq!(event(&s, "message-new-instant")["file"], Value::Null);
    assert_eq!(event(&s, "message-new-instant")["heard"], false);

    // Back to its default: the choice is dropped, not stored as "pack".
    run(
        &page,
        Op::SetEvent {
            name: "message-new-instant".into(),
            choice: "pack".into(),
        },
    )
    .await;
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(event(&s, "message-new-instant")["choice"], "pack");
    assert!(
        event(&s, "message-new-instant")["file"]
            .as_str()
            .unwrap()
            .contains("uq-retro")
    );

    let out = run(&page, Op::ResetChoices).await;
    assert_eq!(out.error, None);
    let s = run(&page, Op::Refresh).await.state;
    assert_eq!(event(&s, "screen-capture")["choice"], "pack");
    let windows = s["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == "windows")
        .unwrap();
    assert_eq!(windows["on"], false);
}

#[tokio::test]
async fn refuses_other_keys_and_bad_choices() {
    let r = fake_uqd::rig(State::default()).await;
    let (_dir, t) = themes();
    let page = SoundsState::with_themes(r.client.clone(), t);
    let out = run(
        &page,
        Op::SetSetting {
            key: "night.enabled".into(),
            value: json!(true),
        },
    )
    .await;
    assert!(out.error.is_some());
    let out = run(
        &page,
        Op::SetSetting {
            key: "sounds.events".into(),
            value: json!({}),
        },
    )
    .await;
    assert!(out.error.is_some());
    let out = run(
        &page,
        Op::SetEvent {
            name: "bell".into(),
            choice: "file:relative.oga".into(),
        },
    )
    .await;
    assert!(out.error.is_some());
    let out = run(
        &page,
        Op::SetGroup {
            id: "nope".into(),
            on: true,
        },
    )
    .await;
    assert!(out.error.is_some());
}

#[test]
fn heard_ignores_the_master_switch_and_groups() {
    let (_dir, t) = themes();
    let s = SoundSettings {
        enabled: false,
        ..Default::default()
    };
    assert!(heard(&s, &t, "message-new-instant").is_some());
    // Window sounds are off by default but the play button still plays them (none here).
    assert!(heard(&s, &t, "window-close").is_none());
}

#[test]
fn file_choices_must_be_real_sound_files() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("my bell.ogg");
    std::fs::write(&f, b"x").unwrap();
    let url = format!("file://{}", f.display()).replace(' ', "%20");
    assert_eq!(choice_for_file(&url), Some(format!("file:{}", f.display())));
    assert_eq!(choice_for_file("file:///nope/missing.ogg"), None);
    let txt = dir.path().join("notes.txt");
    std::fs::write(&txt, b"x").unwrap();
    assert_eq!(choice_for_file(&txt.display().to_string()), None);
}
