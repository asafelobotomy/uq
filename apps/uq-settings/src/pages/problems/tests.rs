use super::*;
use std::sync::Mutex as StdMutex;
use uq_core::drive_health::fake;
use uq_core::test_bus::connect;

use crate::pages::fake_system::SysRig;

static COPIED: StdMutex<Vec<String>> = StdMutex::new(Vec::new());

fn copy_ok(t: &str) -> Result<(), String> {
    COPIED.lock().unwrap().push(t.to_string());
    Ok(())
}
fn copy_missing(_: &str) -> Result<(), String> {
    Err("copying needs wl-clipboard, which isn't installed".into())
}
fn open_ok(_: &std::path::Path) -> Result<(), String> {
    Ok(())
}
fn no_journal(_: &Query, _: &Registry) -> std::io::Result<Vec<Entry>> {
    Ok(vec![
        entry(Some("HYPR-003"), 1),
        entry(Some("HYPR-003"), 3),
        entry(Some("LAUNCH-001"), 2),
        entry(None, 4),
    ])
}

fn entry(code: Option<&str>, t: i64) -> Entry {
    let reg = Registry::builtin();
    Entry {
        time_us: t * 1_000_000,
        first_us: t * 1_000_000,
        source: "uqd".into(),
        severity: code
            .and_then(|c| reg.get(c))
            .map_or(Severity::Warn, |c| c.severity),
        code: code.map(str::to_string),
        message: format!("[{}] x", code.unwrap_or("-")),
        count: 1,
    }
}

fn setup() -> (tempfile::TempDir, ProblemsState) {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().to_string_lossy().into_owned();
    let dirs = Dirs::from_vars(&|k| (k == "HOME").then(|| home.clone()));
    let run = dirs.quickshell.join("run9");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(
        run.join("report.txt"),
        "===== Instance Information =====\nSignal: Aborted (6)\nConfig Path: /usr/share/uq/shell\n",
    )
    .unwrap();
    let s = ProblemsState::with(dirs, Paths::under(root.path()), Registry::builtin().clone())
        .with_io(copy_ok, open_ok, no_journal)
        .with_dupes(dupes::Dupes::with(
            root.path().join("state"),
            uq_core::dupe_apps::Sources::default,
            dupes::remove_copy,
        ));
    (root, s)
}

#[tokio::test]
async fn crashes_and_grouped_problems_are_shown() {
    let (_root, s) = setup();
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["hours"], DEFAULT_HOURS);
    assert_eq!(v["crashes"][0]["title"], "uQ's shell crashed");
    assert_eq!(v["crashes"][0]["code"], "CRASH-001");
    assert_eq!(v["problems"].as_array().unwrap().len(), 2);
    assert_eq!(v["problems"][0]["code"], "HYPR-003");
    assert_eq!(v["problems"][0]["count"], 2);
    assert_eq!(v["problems"][0]["title"], "Talking to Hyprland failed");
    assert_eq!(v["errors"], 1);
    assert_eq!(v["other"], 1);
    assert_eq!(v["duplicates"]["groups"], serde_json::json!([]));
}

#[tokio::test]
async fn copy_puts_the_crash_report_on_the_clipboard() {
    let (_root, s) = setup();
    s.apply(Op::Copy {
        id: "qs-run9".into(),
    })
    .await
    .unwrap();
    let copied = COPIED.lock().unwrap().pop().unwrap();
    assert!(
        copied.starts_with("# uQ's shell crashed — uQ crash report"),
        "{copied}"
    );
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["notice"]["seq"], 1);
    // Seen now: the report is saved beside the crash.
    assert!(crash::find(&s.dirs, "run9").unwrap().reported);
}

#[tokio::test]
async fn without_a_clipboard_tool_it_says_where_the_report_is() {
    let (_root, s) = setup();
    let s = s.with_io(copy_missing, open_ok, no_journal);
    let e = s
        .apply(Op::Copy {
            id: "qs-run9".into(),
        })
        .await
        .unwrap_err();
    let text = e.to_string();
    assert!(
        text.contains("wl-clipboard") && text.contains("report.md"),
        "{text}"
    );
}

#[tokio::test]
async fn a_dismissed_crash_leaves_the_list() {
    let (_root, s) = setup();
    s.apply(Op::Dismiss {
        id: "qs-run9".into(),
    })
    .await
    .unwrap();
    let v = s.snapshot().await.unwrap();
    assert!(v["crashes"].as_array().unwrap().is_empty());
    assert!(s.apply(Op::Dismiss { id: "gone".into() }).await.is_err());
    s.apply(Op::SetHours { hours: 900 }).await.unwrap();
    assert_eq!(s.snapshot().await.unwrap()["hours"], 168);
}

#[tokio::test]
async fn drives_are_listed_and_checked_on_request() {
    let mut rig = SysRig::new();
    let conn = connect(&rig.bus).await;
    let disks = fake::serve(&conn).await;
    rig.keep(conn);
    disks.lock().unwrap().bad = 1640;
    let (_root, s) = setup();
    let s = s.with_drives(drives::Drives::new(rig.system()));
    let v = s.snapshot().await.unwrap()["driveHealth"].take();
    assert_eq!(v["available"], true);
    assert_eq!(v["drives"][0]["level"], "good");
    assert_eq!(v["drives"][0]["percent_used"], 7);
    assert_eq!(v["drives"][1]["level"], "failing");
    assert_eq!(v["drives"][1]["findings"][0]["key"], "bad-sectors");
    assert_eq!(v["drives"][2]["level"], "unknown");
    assert!(
        disks.lock().unwrap().updates.is_empty(),
        "looking wakes nothing"
    );
    s.apply(Op::CheckDrives).await.unwrap();
    assert_eq!(disks.lock().unwrap().updates.len(), 2);
}

#[tokio::test]
async fn without_udisks_the_page_names_the_package() {
    let rig = SysRig::new();
    let (_root, s) = setup();
    let s = s.with_drives(drives::Drives::new(rig.system()));
    let v = s.snapshot().await.unwrap()["driveHealth"].take();
    assert_eq!(v["available"], false);
    assert_eq!(v["package"], "udisks2");
    let e = s.apply(Op::CheckDrives).await.unwrap_err();
    assert!(e.to_string().contains("udisks2"), "{e}");
}
