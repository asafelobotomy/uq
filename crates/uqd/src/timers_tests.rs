use super::*;
use crate::compositor::fake::FakeCompositor;
use crate::system::FakeSystem;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex;
use uq_core::paths::Paths;

fn desktop(dir: &std::path::Path) -> Desktop {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Paths::under(dir);
    paths.themes_dir = repo.join("themes");
    paths.templates_dir = repo.join("templates");
    let comp = Arc::new(FakeCompositor::running());
    Desktop::new(paths, comp, Arc::new(FakeSystem::default())).unwrap()
}

fn listed(d: &Desktop) -> Value {
    serde_json::from_str(&d.timers_json()).unwrap()
}

#[tokio::test]
async fn a_timer_rings_by_itself_and_stops() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = desktop(dir.path());
    let mut events = d.subscribe();
    let tea = "timer 1 sec tea";
    assert_eq!(d.add_timer(tea).unwrap().name, "Tea");
    let shared = Arc::new(Mutex::new(d));
    let task = tokio::spawn(run(shared.clone()));
    let rang = async {
        loop {
            if let Ok(Event::TimersChanged(json)) = events.recv().await
                && json.contains("\"ringing\":true")
            {
                return;
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(10), rang)
        .await
        .expect("it rings");
    let mut d = shared.lock().await;
    d.change_timer("1", "snooze").unwrap();
    assert_eq!(listed(&d)[0].get("ringing"), None);
    d.change_timer("1", "remove").unwrap();
    assert_eq!(listed(&d), serde_json::json!([]));
    task.abort();
}

#[tokio::test]
async fn they_are_there_after_a_restart_and_bad_changes_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = desktop(dir.path());
    d.add_timer("alarm 7:30 weekdays").unwrap();
    assert!(d.change_timer("1", "stop").is_err(), "it isn't ringing");
    assert!(d.change_timer("9", "remove").is_err());
    assert!(d.change_timer("1", "explode").is_err());
    d.change_timer("1", "toggle").unwrap();
    let again = desktop(dir.path());
    assert_eq!(listed(&again)[0]["time"], "07:30");
    assert_eq!(listed(&again)[0]["off"], true);
}
