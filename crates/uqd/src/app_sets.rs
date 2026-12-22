//! App sets: the apps you have open now, kept under a name, and opened again on their workspaces
//! when you ask (look=see>do_, Settings › Startup, `uqctl sets`). They are kept in
//! `app-sets.json` beside `state.toml` and read when they are asked for. Windows are matched to
//! apps as "restore last session" does it (`session/snapshot.rs`).

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;
use uq_core::desktop_entry::valid_desktop_id;
use uq_core::settings::clean_text;

use crate::autostart::{SharedRunner, run_now};
use crate::dbus::{SharedDesktop, UqError};
use crate::service::Event;
use crate::session::snapshot::{self, Known, MAX_APPS, SessionApp};
use crate::session::{SKIP, known};

pub const FILE: &str = "app-sets.json";
pub const MAX_SETS: usize = 20;
pub const MAX_NAME: usize = 40;
const MAX_FILE: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AppSet {
    name: String,
    apps: Vec<SessionApp>,
}

/// The kept sets; a file that can't be read is none, and entries that can't be are left out.
fn load(file: &Path) -> Vec<AppSet> {
    if std::fs::metadata(file).map_or(true, |m| m.len() > MAX_FILE) {
        return Vec::new();
    }
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let all: Vec<AppSet> = serde_json::from_str(&text).unwrap_or_default();
    all.into_iter()
        .filter(|s| !s.name.is_empty() && clean_text(&s.name, MAX_NAME) == s.name)
        .map(|mut s| {
            s.apps
                .retain(|a| valid_desktop_id(&a.id) && (1..=1000).contains(&a.workspace));
            s.apps.truncate(MAX_APPS);
            s
        })
        .take(MAX_SETS)
        .collect()
}

fn save(file: &Path, all: &[AppSet]) -> Result<(), UqError> {
    let text = serde_json::to_string(all).map_err(|e| UqError::Io(e.to_string()))?;
    uq_core::atomic::atomic_write(file, &text).map_err(|e| UqError::Io(e.to_string()))
}

/// Keep `apps` as `name`, in place of a set that has the name already (in any case).
fn put(all: &mut Vec<AppSet>, name: &str, apps: Vec<SessionApp>) -> Result<(), String> {
    let name = clean_text(name.trim(), MAX_NAME);
    if name.is_empty() {
        return Err("Give the set a name.".into());
    }
    if apps.is_empty() {
        return Err("No app that can be opened again has a window now.".into());
    }
    let same = |s: &AppSet| s.name.to_lowercase() == name.to_lowercase();
    match all.iter().position(same) {
        Some(i) => all[i] = AppSet { name, apps },
        None if all.len() >= MAX_SETS => {
            return Err(format!(
                "There are {MAX_SETS} sets already; remove one first."
            ));
        }
        None => all.push(AppSet { name, apps }),
    }
    Ok(())
}

/// The apps of `set` with no window now.
fn missing(set: &[SessionApp], open: &[SessionApp]) -> Vec<SessionApp> {
    set.iter()
        .filter(|a| !open.iter().any(|o| o.id == a.id))
        .cloned()
        .collect()
}

/// `[{name, apps: [{id, name, workspace}]}]` as JSON.
fn list(all: &[AppSet], apps: &[Known]) -> String {
    let sets = all.iter().map(|s| {
        let apps = s.apps.iter().map(|a| {
            let known = apps.iter().find(|k| k.id == a.id);
            let name = known.map_or(a.id.trim_end_matches(".desktop"), |k| k.title.as_str());
            json!({"id": a.id, "name": name, "workspace": a.workspace})
        });
        json!({"name": s.name, "apps": apps.collect::<Vec<_>>()})
    });
    json!(sets.collect::<Vec<_>>()).to_string()
}

/// One request: `list`, or `save`, `open` or `remove` the set called `name`. The list as it is
/// afterwards, as JSON.
pub async fn ask(
    desktop: &SharedDesktop,
    runner: &SharedRunner,
    what: &str,
    name: &str,
) -> Result<String, UqError> {
    let (file, comp, dirs) = {
        let d = desktop.lock().await;
        (
            d.paths().state_file.with_file_name(FILE),
            d.comp.clone(),
            d.paths().startup.app_dirs(),
        )
    };
    let apps = known(dirs).await;
    let open = || async {
        let reply = comp.clients().await;
        let reply = reply.map_err(|_| UqError::Io("Hyprland didn't say what is open.".into()))?;
        Ok::<_, UqError>(snapshot::from_clients(&reply, &apps, &SKIP))
    };
    let mut all = load(&file);
    let at = all.iter().position(|s| s.name == name);
    match (what, at) {
        ("list", _) => {}
        ("save", _) => {
            put(&mut all, name, open().await?).map_err(UqError::InvalidArgument)?;
            save(&file, &all)?;
        }
        ("remove", Some(i)) => {
            all.remove(i);
            save(&file, &all)?;
        }
        ("open", Some(i)) => {
            let wanted = missing(&all[i].apps, &open().await?);
            start(desktop, runner, &wanted).await;
        }
        ("open" | "remove", None) => {
            return Err(UqError::InvalidArgument(
                "That set isn't there any more.".into(),
            ));
        }
        _ => {
            return Err(UqError::InvalidArgument(format!(
                "unknown request {what:?}"
            )));
        }
    }
    Ok(list(&all, &apps))
}

/// Start `apps`, each one's first windows going to its workspace.
async fn start(desktop: &SharedDesktop, runner: &SharedRunner, apps: &[SessionApp]) {
    let (plan, env, events) = {
        let d = desktop.lock().await;
        let plan = d.restore_plan(apps, &BTreeSet::new());
        (plan, d.child_env(), d.events.clone())
    };
    for (entry, workspace) in plan {
        let events = events.clone();
        let emit = move || {
            let _ = events.send(Event::AutostartChanged);
        };
        run_now(runner, &entry, env.clone(), Some(workspace), emit).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, workspace: i64) -> SessionApp {
        SessionApp {
            id: id.into(),
            workspace,
        }
    }

    #[test]
    fn a_set_is_kept_under_its_name_once() {
        let mut all = Vec::new();
        assert!(put(&mut all, " ", vec![app("a.desktop", 1)]).is_err());
        assert!(put(&mut all, "Work", Vec::new()).is_err());
        put(&mut all, "Work", vec![app("a.desktop", 1)]).unwrap();
        put(&mut all, "work", vec![app("b.desktop", 2)]).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].apps, [app("b.desktop", 2)]);
        for i in 1..MAX_SETS {
            put(&mut all, &format!("s{i}"), vec![app("a.desktop", 1)]).unwrap();
        }
        assert!(put(&mut all, "more", vec![app("a.desktop", 1)]).is_err());
        put(&mut all, "WORK", vec![app("a.desktop", 1)]).unwrap();
    }

    #[test]
    fn only_what_isnt_open_is_started() {
        let set = [app("a.desktop", 1), app("b.desktop", 2)];
        assert_eq!(missing(&set, &[app("a.desktop", 7)]), [app("b.desktop", 2)]);
    }

    #[test]
    fn the_file_survives_and_bad_entries_are_left_out() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join(FILE);
        assert!(load(&file).is_empty());
        let mut all = Vec::new();
        put(&mut all, "Work", vec![app("a.desktop", 1)]).unwrap();
        save(&file, &all).unwrap();
        assert_eq!(load(&file), all);
        std::fs::write(
            &file,
            r#"[{"name":"","apps":[]},{"name":"W","apps":[{"id":"../x","workspace":1},{"id":"b.desktop","workspace":2},{"id":"c.desktop","workspace":-5}]}]"#,
        )
        .unwrap();
        let all = load(&file);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].apps, [app("b.desktop", 2)]);
        let known = Known {
            id: "b.desktop".into(),
            title: "Bee".into(),
            names: Vec::new(),
        };
        let v: serde_json::Value = serde_json::from_str(&list(&all, &[known])).unwrap();
        assert_eq!(v[0]["apps"][0]["name"], "Bee");
    }
}
