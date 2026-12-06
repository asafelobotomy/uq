use super::*;
use serde_json::json;
use std::fs;
use std::path::Path;

fn theme(root: &Path, name: &str, inherits: &str, files: &[&str]) {
    let d = root.join(name);
    fs::create_dir_all(d.join("stereo")).unwrap();
    fs::write(
        d.join("index.theme"),
        format!("[Sound Theme]\nName={name}\nInherits={inherits}\nDirectories=stereo\n"),
    )
    .unwrap();
    for f in files {
        fs::write(d.join("stereo").join(f), b"x").unwrap();
    }
}

fn setup() -> (tempfile::TempDir, Themes) {
    let t = tempfile::tempdir().unwrap();
    let sys = t.path().join("sys");
    theme(
        &sys,
        "freedesktop",
        "",
        &[
            "message-new-instant.oga",
            "bell.oga",
            "complete.oga",
            "dialog-error.oga",
        ],
    );
    theme(&sys, "uq-base", "", &["dialog-warning.oga"]);
    theme(
        &sys,
        "uq",
        "uq-base",
        &[
            "message-new-instant.oga",
            "uq-silence.oga",
            "screen-capture.oga",
        ],
    );
    theme(&sys, "uq-retro", "uq", &["bell.oga"]);
    let themes = Themes::new(vec![t.path().join("home"), sys]);
    (t, themes)
}

fn tail(p: Option<std::path::PathBuf>) -> Option<String> {
    p.map(|p| {
        let n = p.components().rev().take(3).collect::<Vec<_>>();
        n.iter()
            .rev()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    })
}

#[test]
fn fifty_six_unique_events_in_known_groups() {
    let mut names: Vec<_> = EVENTS.iter().map(|e| e.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), EVENTS.len());
    for e in EVENTS {
        assert!(valid_sound_name(e.name), "{}", e.name);
        for f in e.fallbacks {
            assert!(valid_sound_name(f));
        }
    }
    for g in Group::ALL {
        assert_eq!(Group::from_id(g.id()), Some(g));
        assert!(EVENTS.iter().any(|e| e.group == g), "{g:?} has events");
    }
}

#[test]
fn lookup_follows_the_pack_then_fallbacks_then_freedesktop() {
    let (_t, th) = setup();
    assert_eq!(
        tail(th.lookup("uq", "message-new-instant")).as_deref(),
        Some("uq/stereo/message-new-instant.oga")
    );
    // Not in uq: its parent uq-base has it.
    assert_eq!(
        tail(th.lookup("uq", "dialog-warning")).as_deref(),
        Some("uq-base/stereo/dialog-warning.oga")
    );
    // uq-notification-urgent falls back to dialog-warning in the pack before freedesktop.
    assert_eq!(
        tail(th.lookup("uq", "uq-notification-urgent")).as_deref(),
        Some("uq-base/stereo/dialog-warning.oga")
    );
    // The pack's own fallback (dialog-warning) wins over freedesktop's exact file.
    assert_eq!(
        tail(th.lookup("uq", "dialog-error")).as_deref(),
        Some("uq-base/stereo/dialog-warning.oga")
    );
    // Only freedesktop has it.
    assert_eq!(
        tail(th.lookup("uq", "complete")).as_deref(),
        Some("freedesktop/stereo/complete.oga")
    );
    // Dash-stripping: message-new-email -> message-new-instant (fallback) in uq.
    assert_eq!(
        tail(th.lookup("uq", "message-new-email")).as_deref(),
        Some("uq/stereo/message-new-instant.oga")
    );
    // retro inherits uq.
    assert_eq!(
        tail(th.lookup("uq-retro", "screen-capture")).as_deref(),
        Some("uq/stereo/screen-capture.oga")
    );
    assert_eq!(
        tail(th.lookup("uq-retro", "bell")).as_deref(),
        Some("uq-retro/stereo/bell.oga")
    );
    assert!(th.lookup("uq", "nothing-like-this").is_none());
}

#[test]
fn names_to_try_keeps_exact_names_first() {
    assert_eq!(
        names_to_try("message-new-email"),
        [
            "message-new-email",
            "message-new-instant",
            "message",
            "message-new"
        ]
    );
}

#[test]
fn chain_survives_loops() {
    let t = tempfile::tempdir().unwrap();
    theme(t.path(), "a", "b", &[]);
    theme(t.path(), "b", "a,freedesktop", &[]);
    assert_eq!(Themes::new(vec![t.path().into()]).chain("a"), ["a", "b"]);
}

#[test]
fn resolve_respects_switches_and_choices() {
    let (t, th) = setup();
    let mut s = SoundSettings::default();
    assert!(resolve(&s, &th, "message-new-instant").is_some());
    // Off by default: window sounds (group) and screen lock (event).
    assert!(resolve(&s, &th, "window-new").is_none());
    assert!(resolve(&s, &th, "desktop-screen-lock").is_none());
    s.apply(
        "sounds.events",
        &json!({"message-new-instant": "none", "desktop-screen-lock": "pack:retro"}),
    )
    .unwrap();
    assert!(resolve(&s, &th, "message-new-instant").is_none());
    s.apply("sounds.events", &json!({"bell-terminal": "pack:retro"}))
        .unwrap();
    assert_eq!(
        tail(resolve(&s, &th, "bell-terminal")).as_deref(),
        Some("uq-retro/stereo/bell.oga")
    );
    let own = t.path().join("ding.wav");
    fs::write(&own, b"x").unwrap();
    s.apply(
        "sounds.events",
        &json!({"complete-download": format!("file:{}", own.display())}),
    )
    .unwrap();
    assert_eq!(resolve(&s, &th, "complete-download"), Some(own));
    s.apply("sounds.groups", &json!({"tasks": false})).unwrap();
    assert!(resolve(&s, &th, "complete-download").is_none());
    s.apply("sounds.pack", &json!("silent")).unwrap();
    assert!(resolve(&s, &th, "message-new-email").is_none());
    s.apply("sounds.pack", &json!("uq")).unwrap();
    s.apply("sounds.enabled", &json!(false)).unwrap();
    assert!(resolve(&s, &th, "message-new-email").is_none());
    // Preview ignores the switches.
    assert!(preview(&th, "uq", "message-new-email").is_some());
    assert!(preview(&th, "silent", "bell").is_none());
}

#[test]
fn settings_keys_validate() {
    let mut s = SoundSettings::default();
    assert!(s.apply("sounds.volume", &json!(101)).is_err());
    assert!(s.apply("sounds.pack", &json!("../x")).is_err());
    assert!(s.apply("sounds.groups", &json!({"bogus": true})).is_err());
    assert!(
        s.apply("sounds.events", &json!({"bell": "file:relative.oga"}))
            .is_err()
    );
    assert!(
        s.apply("sounds.events", &json!({"bell": "file:/a/../b.oga"}))
            .is_err()
    );
    assert!(s.apply("sounds.events", &json!({"Bell": "none"})).is_err());
    assert!(
        s.apply("sounds.events", &json!({"bell": "file:/x/y.mp3"}))
            .is_err()
    );
    // Defaults aren't stored.
    s.apply("sounds.groups", &json!({"alerts": true, "windows": true}))
        .unwrap();
    assert_eq!(s.groups.len(), 1);
    assert_eq!(s.apply("sounds.nope", &json!(1)).unwrap(), false);
}

#[test]
fn custom_theme_links_choices_and_silence() {
    let t = tempfile::tempdir().unwrap();
    let sys = t.path().join("usr/share");
    theme(
        &sys.join("sounds"),
        "uq",
        "",
        &["uq-silence.oga", "bell.oga"],
    );
    theme(&sys.join("sounds"), "uq-retro", "uq", &["bell.oga"]);
    let mut paths = crate::paths::StartupPaths::under(t.path());
    paths.data_dirs = vec![sys];
    let mut s = SoundSettings::default();
    s.apply("sounds.pack", &json!("retro")).unwrap();
    s.apply(
        "sounds.events",
        &json!({"message-new-instant": "none", "bell-terminal": "pack:uq"}),
    )
    .unwrap();
    let dir = write_custom_theme(&paths, &s).unwrap();
    let index = fs::read_to_string(dir.join("index.theme")).unwrap();
    assert!(index.contains("Inherits=uq-retro,freedesktop"), "{index}");
    let link = |n: &str| fs::read_link(dir.join("stereo").join(format!("{n}.oga"))).ok();
    assert!(
        link("message-new-instant")
            .unwrap()
            .ends_with("uq/stereo/uq-silence.oga")
    );
    assert!(
        link("bell-terminal")
            .unwrap()
            .ends_with("uq/stereo/bell.oga")
    );
    // Off by default -> silent for apps; windows group off -> silent.
    assert!(link("desktop-screen-lock").is_some());
    assert!(link("window-new").is_some());
    // Left to the pack: no link.
    assert!(link("complete-download").is_none());
    // A second write drops links no longer wanted.
    s.apply("sounds.events", &json!({})).unwrap();
    s.apply("sounds.groups", &json!({"windows": true})).unwrap();
    write_custom_theme(&paths, &s).unwrap();
    assert!(link("message-new-instant").is_none());
    assert!(link("window-new").is_none());
}
