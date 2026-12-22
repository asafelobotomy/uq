use super::*;
use crate::compositor::fake::FakeCompositor;
use crate::service::Desktop;
use crate::system::FakeSystem;
use std::sync::Arc;
use tokio::sync::Mutex;
use uq_core::history::Origin;
use uq_core::paths::Paths;

const GAMING: &str = "format = 1\nid = \"gaming\"\nname = \"Gaming\"\n[look]\ngaps_in = 0\n";
const WORK: &str = "format = 1\nid = \"work\"\nname = \"Work\"\n[look]\ngaps_in = 8\n";
const GAME_RULE: &str =
    r#"{"rules":[{"id":"game","game":true,"profile":"gaming","notifications":"dnd"}]}"#;

struct Rig {
    dir: tempfile::TempDir,
    w: Watcher,
    comp: Arc<FakeCompositor>,
}

/// A `notify` that keeps its state in the file `held` (`dnd`, `focus:MODE` or empty). Written by
/// another process, so no fork of this one still has it open for writing when it is run.
fn fake_notify(dir: &Path) -> String {
    let script = r#"#!/bin/sh
f="$(dirname "$0")/held"; held="$(cat "$f" 2>/dev/null)"
case "$1 $2" in
"dnd status") ;;
"dnd on") held=dnd ;;
"dnd off" | "focus off") held= ;;
"focus missing") exit 1 ;;
focus*) held="focus:$2" ;;
esac
printf %s "$held" >"$f"
[ "$held" = dnd ] && d=true || d=false
case "$held" in focus:*) m="${held#focus:}" ;; *) m= ;; esac
printf '{"dnd":%s,"focus":"%s"}' "$d" "$m"
"#;
    let path = dir.join("notify");
    let ok = std::process::Command::new("sh")
        .args([
            "-c",
            r#"printf %s "$1" >"$2" && chmod +x "$2""#,
            "sh",
            script,
        ])
        .arg(&path)
        .status()
        .unwrap()
        .success();
    assert!(ok);
    path.to_str().unwrap().into()
}

async fn rig(rules: &str) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Paths::under(dir.path());
    paths.themes_dir = repo.join("themes");
    paths.templates_dir = repo.join("templates");
    let comp = Arc::new(FakeCompositor::running());
    let mut d = Desktop::new(paths, comp.clone(), Arc::new(FakeSystem::default())).unwrap();
    d.startup().await;
    d.set_profile(GAMING, false).unwrap();
    d.set_profile(WORK, false).unwrap();
    d.set_section("auto_profiles", rules, Origin::Settings)
        .await
        .unwrap();
    let (nudge, _) = mpsc::channel(1);
    let file = dir.path().join(MEMO_FILE);
    let program = fake_notify(dir.path());
    let w = Watcher {
        shared: Arc::new(Mutex::new(d)),
        system: None,
        events: None,
        notify: Notify { program },
        memo: Memo::default(),
        file,
        watches: Watches::default(),
        nudge,
    };
    Rig { dir, w, comp }
}

impl Rig {
    fn windows(&self, classes: &[&str]) {
        let all: Vec<Value> = classes
            .iter()
            .map(|c| serde_json::json!({ "class": c }))
            .collect();
        *self.comp.clients_json.lock().unwrap() = Value::from(all).to_string();
    }

    async fn on(&self) -> String {
        let d = self.w.shared.lock().await;
        d.active_profile().map(|a| a.id.clone()).unwrap_or_default()
    }

    fn held(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("held")).unwrap_or_default()
    }
}

#[tokio::test]
async fn a_game_turns_its_profile_on_and_closing_it_puts_both_back() {
    let mut r = rig(GAME_RULE).await;
    r.w.shared.lock().await.apply_profile("work").await.unwrap();
    r.w.pass().await;
    assert_eq!((r.on().await.as_str(), r.held().as_str()), ("work", ""));

    r.windows(&["kitty", "steam_app_620"]);
    r.w.pass().await;
    assert_eq!(
        (r.on().await.as_str(), r.held().as_str()),
        ("gaming", "dnd")
    );
    // uqd restarted in the middle of the game.
    r.w.memo = load(&r.w.file);
    assert_eq!(r.w.memo.on.as_ref().unwrap().rule, "game");
    r.w.pass().await;
    assert_eq!(r.on().await, "gaming");

    r.windows(&["kitty"]);
    r.w.pass().await;
    assert_eq!((r.on().await.as_str(), r.held().as_str()), ("work", ""));
    assert_eq!(load(&r.w.file), Memo::default());
}

#[tokio::test]
async fn a_change_by_hand_wins_until_the_game_ends() {
    let mut r = rig(GAME_RULE).await;
    r.windows(&["steam_app_620"]);
    r.w.pass().await;
    r.w.shared.lock().await.profile_off().await.unwrap();
    r.w.pass().await;
    r.w.pass().await;
    assert_eq!((r.on().await.as_str(), r.held().as_str()), ("", ""));
    r.windows(&[]);
    r.w.pass().await;
    r.windows(&["steam_app_620"]);
    r.w.pass().await;
    assert_eq!(r.on().await, "gaming");
}

#[tokio::test]
async fn a_deleted_rule_puts_things_back() {
    let mut r = rig(GAME_RULE).await;
    r.windows(&["steam_app_620"]);
    r.w.pass().await;
    let none = r#"{"rules":[]}"#;
    let shared = r.w.shared.clone();
    let mut d = shared.lock().await;
    d.set_section("auto_profiles", none, Origin::Settings)
        .await
        .unwrap();
    drop(d);
    assert_eq!(r.w.pass().await, None);
    assert_eq!((r.on().await.as_str(), r.held().as_str()), ("", ""));
}

#[tokio::test]
async fn a_missing_profile_or_noti_fi_is_tried_once_and_left() {
    let mut r = rig(r#"{"rules":[{"id":"game","game":true,"profile":"gone"}]}"#).await;
    r.windows(&["steam_app_620"]);
    r.w.pass().await;
    r.w.pass().await;
    assert_eq!(r.on().await, "");
    assert!(r.w.memo.on.is_none() && r.w.memo.skip.contains("game"));

    let mut r = rig(GAME_RULE).await;
    r.w.notify.program = "/nonexistent/notify".into();
    r.windows(&["steam_app_620"]);
    r.w.pass().await;
    r.w.pass().await;
    assert_eq!(r.on().await, "gaming");
    r.windows(&[]);
    r.w.pass().await;
    assert_eq!(r.on().await, "");
}

#[tokio::test]
async fn focus_modes_change_from_one_to_the_other() {
    let r = rig(r#"{"rules":[]}"#).await;
    let n = &r.w.notify;
    for (from, to) in [
        ("", "work"),
        ("work", "sleep"),
        ("sleep", DND),
        (DND, "work"),
    ] {
        n.set(from, to).await;
        assert_eq!(n.now().await.as_deref(), Some(to), "{from} to {to}");
    }
    n.set("work", "").await;
    assert_eq!(n.now().await.as_deref(), Some(""));
    n.set("", "missing").await;
    assert_eq!(n.now().await.as_deref(), Some(""));
}

/// UPower as the system bus would show it, on a private bus.
#[tokio::test]
async fn the_battery_is_read_from_upower_and_a_desktop_has_none() {
    struct Device(bool);
    #[zbus::interface(name = "org.freedesktop.UPower.Device")]
    impl Device {
        #[zbus(property)]
        fn is_present(&self) -> bool {
            self.0
        }
        #[zbus(property)]
        fn percentage(&self) -> f64 {
            19.6
        }
    }
    struct Power;
    #[zbus::interface(name = "org.freedesktop.UPower")]
    impl Power {
        #[zbus(property)]
        fn on_battery(&self) -> bool {
            true
        }
    }
    for (present, want) in [(true, (Some(true), Some(19))), (false, (None, None))] {
        let bus = uq_core::test_bus::private_bus();
        let _served = zbus::connection::Builder::address(bus.address.as_str())
            .name(UPOWER)
            .serve_at(BATTERY_PATH, Device(present))
            .serve_at(UPOWER_PATH, Power)
            .build()
            .await
            .unwrap();
        let conn = uq_core::test_bus::connect(&bus).await;
        assert_eq!(battery(&conn).await, want);
    }
}
