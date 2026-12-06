use super::*;
use crate::pages::fake_uqd;
use crate::pages::runner::{Outcome, run};
use uq_core::settings::{WallpaperEntry, WallpaperRule};
use uq_core::state::State;
use uq_core::test_bus::{connect, private_bus};

struct Rig {
    r: fake_uqd::Rig,
    state: WallpaperState,
}

impl Rig {
    fn section(&self) -> Value {
        self.r
            .state
            .lock()
            .unwrap()
            .settings
            .section("wallpaper")
            .unwrap()
    }
}

async fn rig(section: Value) -> Rig {
    let mut state = State::default();
    state.settings.set_section("wallpaper", section).unwrap();
    let r = fake_uqd::rig(state).await;
    let state = WallpaperState::new(r.client.clone());
    Rig { r, state }
}

fn two_outputs() -> Value {
    json!({"outputs": {
        "*": {"image": "/usr/share/a.png", "fit": "fill", "interval": 300},
        "DP-1": {"folder": "/usr/share/pics", "fit": "tile", "interval": 60, "color": "#102030"},
    }})
}

fn set(output: &str, entry: Value) -> Op {
    Op::SetEntry {
        output: output.into(),
        entry,
    }
}

#[test]
fn span_offered_only_for_all_displays() {
    assert_eq!(span_refusal("*", Some(&json!("span"))), None);
    assert_eq!(
        span_refusal("DP-1", Some(&json!("span"))),
        Some("Span works only for All displays")
    );
    assert_eq!(span_refusal("DP-1", Some(&json!("fill"))), None);
    assert_eq!(span_refusal("DP-1", None), None);
}

#[tokio::test]
async fn span_is_refused_for_one_display_and_accepted_for_all() {
    let r = rig(two_outputs()).await;
    let patch = |output: &str, patch: Value| Op::PatchEntry {
        output: output.into(),
        patch,
    };
    let out = run(&r.state, patch("DP-1", json!({"fit": "span"}))).await;
    assert_eq!(
        out.error.as_deref(),
        Some("Span works only for All displays")
    );
    assert_eq!(r.section()["outputs"]["DP-1"]["fit"], "tile");
    let entry = json!({"fit": "span", "interval": 300});
    let out = run(&r.state, set("DP-1", entry)).await;
    assert_eq!(
        out.error.as_deref(),
        Some("Span works only for All displays")
    );

    let out = run(&r.state, patch("*", json!({"fit": "span"}))).await;
    assert_eq!(out.error, None);
    assert_eq!(r.section()["outputs"]["*"]["fit"], "span");
    // A display that starts from a spanning "*" gets its own picture filled, not spanned.
    let out = run(
        &r.state,
        patch("DP-9", json!({"image": "/usr/share/c.png"})),
    )
    .await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["outputs"]["DP-9"]["fit"], "fill");
    assert_eq!(out.state["outputs"]["DP-9"]["image"], "/usr/share/c.png");
}

#[test]
fn dialog_urls_become_local_paths() {
    assert_eq!(
        local_path("file:///home/a/My%20Pics/%C3%A9t%C3%A9.png").as_deref(),
        Some("/home/a/My Pics/\u{e9}t\u{e9}.png")
    );
    assert_eq!(local_path("file:///a%23b%25").as_deref(), Some("/a#b%"));
    assert_eq!(local_path("file://localhost/x").as_deref(), Some("/x"));
    assert_eq!(
        local_path("/already/a/path").as_deref(),
        Some("/already/a/path")
    );
    assert_eq!(local_path("file://host/x"), None);
    assert_eq!(local_path("https://example.com/x.png"), None);
    assert_eq!(local_path("file:///bad%FF"), None);
    assert_eq!(local_path(""), None);
}

#[test]
fn missing_image_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("good.png");
    std::fs::write(&good, b"x").unwrap();
    let gone = dir.path().join("gone.png");
    let empty = dir.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    std::fs::write(empty.join("notes.txt"), b"x").unwrap();
    let pics = dir.path().join("pics");
    std::fs::create_dir(&pics).unwrap();
    std::fs::write(pics.join("a.JPG"), b"x").unwrap();

    let entry = |image: Option<&Path>, folder: Option<&Path>| WallpaperEntry {
        image: image.map(Into::into),
        folder: folder.map(Into::into),
        ..WallpaperEntry::default()
    };
    let w = Wallpaper {
        outputs: BTreeMap::from([
            ("*".into(), entry(Some(&good), None)),
            ("DP-1".into(), entry(Some(&gone), None)),
            ("DP-2".into(), entry(None, Some(&empty))),
            ("DP-3".into(), entry(None, Some(&pics))),
            ("DP-4".into(), entry(None, Some(&dir.path().join("nope")))),
            ("eDP-1".into(), entry(None, None)),
        ]),
    };
    let p = problems(&w);
    assert_eq!(
        p.keys().map(String::as_str).collect::<Vec<_>>(),
        ["DP-1", "DP-2", "DP-4"]
    );
    assert_eq!(
        p["DP-1"],
        format!("The image can't be read: {}", gone.display())
    );
    assert_eq!(
        p["DP-2"],
        format!("The folder has no readable images: {}", empty.display())
    );

    // A rule's picture is checked too, after the entry's own, and named.
    let mut ruled = entry(Some(&good), None);
    ruled.rules = vec![
        WallpaperRule {
            state: Some("dark".into()),
            folder: Some(pics.clone()),
            ..WallpaperRule::default()
        },
        WallpaperRule {
            name: Some("Nights".into()),
            state: Some("dark".into()),
            image: Some(gone.clone()),
            ..WallpaperRule::default()
        },
    ];
    let w = Wallpaper {
        outputs: BTreeMap::from([("*".into(), ruled)]),
    };
    assert_eq!(
        problems(&w)["*"],
        format!("Nights: The image can't be read: {}", gone.display())
    );
}

#[test]
fn a_fifo_named_like_an_image_does_not_hang() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("x.png");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let entry = |image: Option<&Path>, folder: Option<&Path>| WallpaperEntry {
        image: image.map(Into::into),
        folder: folder.map(Into::into),
        ..WallpaperEntry::default()
    };
    let w = Wallpaper {
        outputs: BTreeMap::from([
            ("DP-1".into(), entry(None, Some(dir.path()))),
            ("DP-2".into(), entry(Some(&fifo), None)),
        ]),
    };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(problems(&w)).unwrap());
    let p = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("the scan hung on a FIFO");
    assert_eq!(
        p.keys().map(String::as_str).collect::<Vec<_>>(),
        ["DP-1", "DP-2"]
    );
}

#[tokio::test]
async fn a_stalled_scan_still_delivers_the_outcome() {
    fn stall(_: &Wallpaper) -> BTreeMap<String, String> {
        std::thread::sleep(Duration::from_secs(3));
        BTreeMap::new()
    }
    let r = rig(two_outputs()).await;
    let state = WallpaperState::with_scan(r.r.client.clone(), stall, Duration::from_millis(100));
    let started = std::time::Instant::now();
    let out = run(&state, set("DP-1", json!({"fit": "fill", "interval": 5}))).await;
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(
        out.error.as_deref(),
        Some(
            "invalid value for wallpaper.outputs.DP-1.interval: must be 0 (no timer) or between 10 and 86400"
        ),
        "a refused write's message still arrives"
    );
    assert_eq!(out.state["problemsSkipped"], true);
    assert_eq!(out.state["problems"], json!({}));
    assert_eq!(out.state["outputs"]["DP-1"]["fit"], "tile");
}

#[tokio::test]
async fn patches_merge_into_the_current_entry() {
    let r = rig(two_outputs()).await;
    let patch = |output: &str, patch: Value| Op::PatchEntry {
        output: output.into(),
        patch,
    };
    let (a, b) = tokio::join!(
        run(
            &r.state,
            patch("DP-1", json!({"image": "/usr/share/b.png"}))
        ),
        run(&r.state, patch("DP-1", json!({"fit": "center"})))
    );
    assert_eq!((a.error, b.error), (None, None));
    let section = r.section();
    let dp1 = &section["outputs"]["DP-1"];
    assert_eq!(dp1["image"], "/usr/share/b.png");
    assert_eq!(dp1["fit"], "center");
    assert_eq!(dp1["folder"], "/usr/share/pics", "untouched fields stay");

    // A display without an entry starts from the "*" entry.
    let out = run(&r.state, patch("DP-9", json!({"fit": "tile"}))).await;
    assert_eq!(
        out.state["outputs"]["DP-9"],
        json!({"image": "/usr/share/a.png", "fit": "tile", "interval": 300})
    );
}

#[tokio::test]
async fn problems_follow_the_state() {
    let r = rig(json!({"outputs": {"*": {"image": "/nonexistent/x.png"}}})).await;
    let out = run(&r.state, Op::Refresh).await;
    assert_eq!(
        out.state["problems"]["*"],
        "The image can't be read: /nonexistent/x.png"
    );
}

#[tokio::test]
async fn set_entry_keeps_other_outputs() {
    let r = rig(two_outputs()).await;
    let entry = json!({"image": "/usr/share/b.png", "fit": "center", "interval": 300});
    let out = run(&r.state, set("DP-2", entry.clone())).await;
    assert_eq!(out.error, None);
    let outputs = &out.state["outputs"];
    assert_eq!(outputs["DP-2"], entry);
    assert_eq!(outputs["*"], two_outputs()["outputs"]["*"]);
    assert_eq!(outputs["DP-1"], two_outputs()["outputs"]["DP-1"]);
    assert_eq!(r.section()["outputs"], *outputs);

    // Replacing an entry replaces all of it.
    let out = run(&r.state, set("DP-1", json!({"fit": "fit", "interval": 10}))).await;
    assert_eq!(
        out.state["outputs"]["DP-1"],
        json!({"fit": "fit", "interval": 10})
    );
    assert_eq!(out.state["outputs"]["DP-2"], entry);
}

#[tokio::test]
async fn clear_entry_removes_only_that_output() {
    let r = rig(two_outputs()).await;
    let out = run(
        &r.state,
        Op::ClearEntry {
            output: "DP-1".into(),
        },
    )
    .await;
    assert_eq!(out.error, None);
    assert_eq!(
        out.state["outputs"],
        json!({"*": two_outputs()["outputs"]["*"]})
    );
    // Clearing an absent output is harmless.
    let out = run(
        &r.state,
        Op::ClearEntry {
            output: "HDMI-9".into(),
        },
    )
    .await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["outputs"].as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn concurrent_entry_changes_both_land() {
    let r = rig(json!({"outputs": {}})).await;
    let (a, b) = tokio::join!(
        run(
            &r.state,
            set("DP-1", json!({"fit": "fill", "interval": 300}))
        ),
        run(
            &r.state,
            set("DP-2", json!({"fit": "tile", "interval": 300}))
        )
    );
    assert_eq!((a.error, b.error), (None, None));
    let section = r.section();
    assert_eq!(section["outputs"].as_object().unwrap().len(), 2);
}

#[tokio::test]
async fn error_restores_state() {
    let r = rig(two_outputs()).await;
    let before = run(&r.state, Op::Refresh).await.state;
    let out = run(&r.state, set("DP-1", json!({"fit": "fill", "interval": 5}))).await;
    assert_eq!(
        out.error.as_deref(),
        Some(
            "invalid value for wallpaper.outputs.DP-1.interval: must be 0 (no timer) or between 10 and 86400"
        )
    );
    assert_eq!(out.state, before);
}

#[tokio::test]
async fn uqd_down_gives_empty_state_without_an_error() {
    let bus = private_bus();
    let state = WallpaperState::new(connect(&bus).await);
    let out = run(&state, Op::Refresh).await;
    assert_eq!(
        out,
        Outcome {
            state: json!({}),
            error: None
        }
    );
}

/// Every field of an output's entry keeps its value: a fresh page object on the same uqd
/// reads back what each `Op` wrote, so no control resets itself.
#[tokio::test]
async fn every_field_round_trips() {
    let rig = rig(json!({})).await;
    let image = json!({"image": "/usr/share/b.png", "fit": "tile", "interval": 600,
                       "color": "#102030"});
    let folder = json!({"folder": "/usr/share/pics", "fit": "center", "interval": 45,
                        "shuffle": true, "change_on": ["wake"],
                        "rules": [{"name": "Nights", "time_from": "21:00", "time_to": "06:00",
                                   "folder": "/usr/share/night"}]});
    for op in [
        set("*", image.clone()),
        set("DP-1", folder.clone()),
        // A patch changes one field and keeps the rest.
        Op::PatchEntry {
            output: "*".into(),
            patch: json!({"fit": "fit"}),
        },
        set("HDMI-A-1", json!({"image": "/usr/share/c.png"})),
        Op::ClearEntry {
            output: "HDMI-A-1".into(),
        },
    ] {
        let out = run(&rig.state, op).await;
        assert_eq!(out.error, None);
    }
    let fresh = WallpaperState::new(rig.r.client.clone());
    let out = run(&fresh, Op::Refresh).await;
    let outputs = &out.state["outputs"];
    assert_eq!(
        outputs["*"],
        json!({"image": "/usr/share/b.png", "fit": "fit",
                                    "interval": 600, "color": "#102030"})
    );
    assert_eq!(
        outputs["DP-1"],
        json!({"folder": "/usr/share/pics", "fit": "center",
                                       "interval": 45, "shuffle": true, "change_on": ["wake"],
                                       "rules": [{"name": "Nights", "time_from": "21:00",
                                                  "time_to": "06:00",
                                                  "folder": "/usr/share/night"}]})
    );
    assert!(outputs.get("HDMI-A-1").is_none(), "{outputs}");
}

#[test]
fn collection_and_presets_need_the_collection() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(collection_json(d.path()), "{}");
    assert_eq!(presets_json(d.path()), "[]");
    std::fs::write(
        d.path().join("collection.json"),
        json!({"version": 1, "collections": [{"id": "night", "name": "Night"}],
               "pictures": [{"id": "a", "title": "A", "author": "X", "source": "https://e/a",
                             "license": "CC0 1.0", "file": "all/a.jpg", "thumb": "thumbs/a.jpg",
                             "collections": ["night"]}]})
        .to_string(),
    )
    .unwrap();
    let c: Value = serde_json::from_str(&collection_json(d.path())).unwrap();
    assert_eq!(
        c["pictures"][0]["file"],
        json!(d.path().join("all/a.jpg").to_str().unwrap())
    );
    let p: Value = serde_json::from_str(&presets_json(d.path())).unwrap();
    assert_eq!(p[0]["id"], "time-of-day");
    assert_eq!(p[0]["rules"].as_array().unwrap().len(), 4);
}
