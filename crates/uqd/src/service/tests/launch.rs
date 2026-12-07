//! Launch counts.

use super::*;

#[tokio::test]
async fn record_launch_throttled() {
    let mut r = rig();
    let t0 = Instant::now();
    r.desktop.record_launch_at("a.desktop", t0);
    r.desktop
        .record_launch_at("a.desktop", t0 + Duration::from_secs(1));
    assert_eq!(counts(&r).get("a"), Some(&2));
    assert_eq!(r.desktop.launch_saves(), 1);
    assert_eq!(
        State::load(&r.desktop.paths().state_file)
            .launch_counts
            .get("a"),
        Some(&1),
        "second launch not yet on disk"
    );
    let evs = drain(&mut r.events);
    assert_eq!(evs.len(), 2);
    assert!(matches!(&evs[1], Event::LaunchCountsChanged(c) if c.get("a") == Some(&2)));
    // Too early: the flush does nothing. After 30 s it writes the dirty count.
    assert_eq!(
        r.desktop.launch_flush_due(t0 + Duration::from_secs(10)),
        Some(t0 + Duration::from_secs(30)),
        "due 30 s after the first save"
    );
    r.desktop
        .flush_launch_counts_at(t0 + Duration::from_secs(10));
    assert_eq!(r.desktop.launch_saves(), 1);
    r.desktop
        .flush_launch_counts_at(t0 + Duration::from_secs(31));
    assert_eq!(r.desktop.launch_saves(), 2);
    assert_eq!(
        State::load(&r.desktop.paths().state_file)
            .launch_counts
            .get("a"),
        Some(&2)
    );
    r.desktop
        .flush_launch_counts_at(t0 + Duration::from_secs(90));
    assert_eq!(r.desktop.launch_saves(), 2, "clean state is not rewritten");
    assert_eq!(
        r.desktop.launch_flush_due(t0 + Duration::from_secs(90)),
        None,
        "nothing to wait for"
    );
}

#[tokio::test]
async fn record_launch_opt_out() {
    let mut r = rig();
    r.desktop
        .set_setting(
            "privacy.record_launches",
            serde_json::json!(false),
            Origin::Settings,
        )
        .await
        .unwrap();
    drain(&mut r.events);
    r.desktop.record_launch("a.desktop");
    assert!(counts(&r).is_empty());
    assert!(drain(&mut r.events).is_empty());
}

#[tokio::test]
async fn launch_count_capped() {
    let mut r = rig();
    r.desktop.state.launch_counts.insert("a".into(), 10_000);
    drain(&mut r.events);
    r.desktop.record_launch("a.desktop");
    assert_eq!(counts(&r).get("a"), Some(&10_000));
    assert!(drain(&mut r.events).is_empty(), "at cap: no emit");
    assert_eq!(
        r.desktop.launch_flush_due(Instant::now()),
        None,
        "at cap: nothing dirty to flush"
    );
}

#[tokio::test]
async fn record_launch_rejects_bad_ids() {
    let mut r = rig();
    r.desktop.record_launch("../evil");
    r.desktop.record_launch("");
    assert!(counts(&r).is_empty());
}

#[tokio::test]
async fn clear_launch_counts_saves_and_emits() {
    let mut r = rig();
    r.desktop.record_launch("a.desktop");
    drain(&mut r.events);
    r.desktop.clear_launch_counts();
    assert!(counts(&r).is_empty());
    assert!(
        State::load(&r.desktop.paths().state_file)
            .launch_counts
            .is_empty()
    );
    assert_eq!(
        drain(&mut r.events),
        vec![Event::LaunchCountsChanged(BTreeMap::new())]
    );
}

#[tokio::test]
async fn prune_drops_uninstalled() {
    let mut r = rig();
    r.desktop.record_launch("keep.desktop");
    r.desktop.record_launch("gone.desktop");
    r.desktop.prune_launch_counts(&|id| id == "keep");
    assert_eq!(counts(&r).keys().collect::<Vec<_>>(), vec!["keep"]);
    assert_eq!(
        State::load(&r.desktop.paths().state_file)
            .launch_counts
            .keys()
            .collect::<Vec<_>>(),
        vec!["keep"]
    );
}

#[tokio::test]
async fn prune_holds_hand_edited_counts_to_the_limits() {
    let mut r = rig();
    let mut counts_on_disk: BTreeMap<String, u32> =
        (0..2050).map(|i| (format!("app{i:04}"), 10 + i)).collect();
    counts_on_disk.insert("bad id".into(), 500);
    counts_on_disk.insert("huge".into(), u32::MAX);
    r.desktop.state.launch_counts = counts_on_disk;
    r.desktop.prune_launch_counts(&|_| true);
    let c = counts(&r);
    assert_eq!(c.len(), 2048, "the most-launched 2048 apps are kept");
    assert!(!c.contains_key("bad id"));
    assert_eq!(c.get("huge"), Some(&10_000), "a count is capped");
    assert!(!c.contains_key("app0000") && !c.contains_key("app0002"));
    assert!(c.contains_key("app0003") && c.contains_key("app2049"));
}

#[tokio::test]
async fn one_count_per_app_with_or_without_the_suffix() {
    let mut r = rig();
    // The shell sends `foo`; `uqctl launch foo.desktop` (a Settings page's Open button) the file name.
    r.desktop.record_launch("foo");
    r.desktop.record_launch("foo.desktop");
    assert_eq!(counts(&r), BTreeMap::from([("foo".to_string(), 2)]));
    // Counts an earlier uQ kept apart are added up at startup.
    r.desktop.state.launch_counts = BTreeMap::from([
        ("foo".to_string(), 3),
        ("foo.desktop".to_string(), 4),
        ("bar.desktop".to_string(), 1),
        ("gone.desktop".to_string(), 9),
    ]);
    r.desktop.prune_launch_counts(&|id| !id.starts_with("gone"));
    assert_eq!(
        counts(&r),
        BTreeMap::from([("bar".to_string(), 1), ("foo".to_string(), 7)])
    );
    assert_eq!(
        State::load(&r.desktop.paths().state_file).launch_counts,
        counts(&r)
    );
}

#[test]
fn desktop_file_lookup() {
    let dir = tempfile::tempdir().unwrap();
    let apps = dir.path().join("applications");
    fs::create_dir_all(&apps).unwrap();
    fs::write(apps.join("foo.desktop"), "").unwrap();
    let dirs = [dir.path().to_path_buf()];
    assert!(desktop_file_installed("foo.desktop", &dirs));
    assert!(desktop_file_installed("foo", &dirs));
    assert!(!desktop_file_installed("bar.desktop", &dirs));
    assert!(!desktop_file_installed("../foo", &dirs));
    // Telegram's id ends in .desktop; its file is org.telegram.desktop.desktop.
    fs::write(apps.join("org.telegram.desktop.desktop"), "").unwrap();
    assert!(desktop_file_installed("org.telegram.desktop", &dirs));
    // An entry in a subfolder has the folder in its id, joined with `-`.
    fs::create_dir_all(apps.join("kde4")).unwrap();
    fs::write(apps.join("kde4/old-app.desktop"), "").unwrap();
    assert!(desktop_file_installed("kde4-old-app", &dirs));
    assert!(desktop_file_installed("kde4-old-app.desktop", &dirs));
    assert!(!desktop_file_installed("kde4-other", &dirs));
}

#[test]
fn data_dirs_always_include_flatpak_exports() {
    let env = |vars: &'static [(&'static str, &'static str)]| {
        move |k: &str| {
            vars.iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    };
    let p = |s: &str| PathBuf::from(s);
    assert_eq!(
        xdg_data_dirs_from(env(&[("HOME", "/home/u")])),
        [
            p("/home/u/.local/share"),
            p("/usr/local/share"),
            p("/usr/share"),
            p("/home/u/.local/share/flatpak/exports/share"),
            p("/var/lib/flatpak/exports/share"),
        ]
    );
    assert_eq!(
        xdg_data_dirs_from(env(&[
            ("XDG_DATA_HOME", "/d"),
            (
                "XDG_DATA_DIRS",
                "/d/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/share"
            ),
        ])),
        [
            p("/d"),
            p("/d/flatpak/exports/share"),
            p("/var/lib/flatpak/exports/share"),
            p("/usr/share"),
        ],
        "listed folders are not added twice"
    );
}
