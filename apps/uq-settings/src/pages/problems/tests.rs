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
        ))
        .with_services(Vec::new, |_, _| Ok(()));
    (root, s)
}

#[tokio::test]
async fn a_fix_runs_and_the_problem_leaves_the_page() {
    let list = "app = 'Demo'\n[[code]]\nid = 'DEMO-001'\nseverity = 'warn'\ntitle = 't'\nmeans = 'm'\nfix = 'f'\nrun = ['true']\nbutton = 'Mend it'\nask = 'Sure?'\npage = 'demo'\n[[code]]\nid = 'DEMO-002'\nseverity = 'warn'\ntitle = 't'\nmeans = 'm'\nfix = 'f'\nrun = ['false']\nbutton = 'Try'\ncommand = 'x y'\n";
    let (root, mut s) = setup();
    let d = root.path().join("diag");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("demo.toml"), list).unwrap();
    s.reg = Registry::with_apps(&d);
    s.read = |_, _| Ok(vec![entry(Some("DEMO-001"), 1), entry(Some("DEMO-002"), 2)]);
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["problems"][0]["command"], "x y");
    let p = &v["problems"][1];
    assert_eq!(
        (&p["button"], &p["ask"]),
        (&"Mend it".into(), &"Sure?".into())
    );
    assert_eq!((&p["page"], &p["pageName"]), (&"demo".into(), &"".into()));
    let fix = |c: &str| s.apply(Op::Fix { code: c.into() });
    fix("DEMO-001").await.unwrap();
    assert!(fix("DEMO-002").await.is_err());
    assert!(fix("NOPE-001").await.is_err());
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["problems"].as_array().unwrap().len(), 1);
    assert_eq!(v["problems"][0]["code"], "DEMO-002");
    assert!(
        v["notice"]["text"]
            .as_str()
            .unwrap()
            .starts_with("Mend it: done.")
    );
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

fn a_service() -> Vec<Service> {
    vec![Service {
        unit: "notifd.service".into(),
        system: false,
        name: "Notifications".into(),
        why: "It crashed".into(),
        since: 7,
    }]
}

#[tokio::test]
async fn a_known_problem_is_hidden_and_shown_again() {
    let (_root, s) = setup();
    let s = s.with_services(a_service, |_, _| Ok(()));
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["problems"][0]["key"], "HYPR-003|uqd");
    assert_eq!(v["services"][0]["key"], "notifd.service|7");
    for key in ["HYPR-003|uqd", "notifd.service|7"] {
        let hide = |on| Op::Hide {
            key: key.into(),
            on,
        };
        s.apply(hide(true)).await.unwrap();
        let v = s.snapshot().await.unwrap();
        assert_eq!(
            v["hidden"].as_array().unwrap().len() + v["hiddenServices"].as_array().unwrap().len(),
            1
        );
        s.apply(hide(false)).await.unwrap();
    }
    let v = s.snapshot().await.unwrap();
    assert_eq!(v["problems"].as_array().unwrap().len(), 2);
    assert_eq!(v["services"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn only_a_service_that_stopped_is_started() {
    let (_root, s) = setup();
    let s = s.with_services(a_service, |unit, system| {
        assert_eq!((unit, system), ("notifd.service", false));
        Ok(())
    });
    let start = |unit: &str, system| Op::StartService {
        unit: unit.into(),
        system,
    };
    s.apply(start("notifd.service", false)).await.unwrap();
    let v = s.snapshot().await.unwrap();
    assert!(
        v["notice"]["text"]
            .as_str()
            .unwrap()
            .contains("Notifications")
    );
    for (unit, system) in [("other.service", false), ("notifd.service", true)] {
        assert!(s.apply(start(unit, system)).await.is_err(), "{unit}");
    }
}

fn crash_of(id: &str, time: i64, program: &str) -> crash::Crash {
    crash::Crash {
        id: id.into(),
        time,
        kind: crash::Kind::Program(program.into()),
        code: "CRASH-004",
        reason: "Aborted (6)".into(),
        place: vec!["main (reelo)".into()],
        qs_dir: None,
        dir: "/x".into(),
        reported: true,
        dismissed: false,
    }
}

#[test]
fn the_same_crash_is_listed_once() {
    let crashes = [
        crash_of("a", 300, "reelo"),
        crash_of("b", 200, "kyko"),
        crash_of("c", 100, "reelo"),
    ];
    // The system noted one of them too, and a crash of an app without reports of its own.
    let noted = |source: &str, t| Entry {
        source: source.into(),
        ..entry(Some("CRASH-006"), t)
    };
    let v = view::state(
        &crashes,
        vec![noted("reelo", 301), noted("game", 301), noted("reelo", 900)],
        &[],
        &hidden::Hidden::default(),
        Registry::builtin(),
        24,
    );
    let got = v["crashes"].as_array().unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!((&got[0]["id"], &got[0]["count"]), (&"a".into(), &2.into()));
    assert_eq!(got[0]["first"], 100);
    let times: Vec<_> = v["problems"].as_array().unwrap().iter().collect();
    assert_eq!(times.len(), 2, "{times:?}");
    assert_eq!(times[0]["time"], 900);
}

#[tokio::test]
async fn every_crash_is_dismissed_at_once() {
    let (_root, s) = setup();
    s.apply(Op::Dismiss { id: String::new() }).await.unwrap();
    let v = s.snapshot().await.unwrap();
    assert!(v["crashes"].as_array().unwrap().is_empty());
}

#[test]
fn a_code_that_names_a_page_names_one_there_is() {
    for c in Registry::builtin().all() {
        if let Some(p) = &c.page {
            assert!(crate::registry::find(p).is_some(), "{}: {p}", c.id);
        }
    }
    let v = view::state(
        &[],
        vec![entry(Some("SYS-002"), 1)],
        &[],
        &hidden::Hidden::default(),
        Registry::builtin(),
        24,
    );
    assert_eq!(v["problems"][0]["pageName"], "Power");
}
