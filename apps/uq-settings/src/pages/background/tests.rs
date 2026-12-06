use super::*;
use std::sync::Mutex as StdMutex;

#[derive(Default)]
struct FakeStore {
    perms: StdMutex<BTreeMap<String, Vec<String>>>,
    fail: Option<String>,
}

impl Store for FakeStore {
    fn lookup(&self) -> BoxFuture<'_, Result<BTreeMap<String, Vec<String>>, String>> {
        Box::pin(async move {
            match &self.fail {
                Some(e) => Err(e.clone()),
                None => Ok(self.perms.lock().unwrap().clone()),
            }
        })
    }
    fn set(&self, app: String, allowed: bool) -> BoxFuture<'_, Result<(), String>> {
        Box::pin(async move {
            let word = if allowed { "yes" } else { "no" };
            self.perms.lock().unwrap().insert(app, vec![word.into()]);
            Ok(())
        })
    }
}

fn app(id: &str, name: &str) -> AppEntry {
    AppEntry {
        id: id.into(),
        name: name.into(),
        icon: format!("{name}-icon"),
        terminal_emulator: false,
        wm_class: None,
        exec_name: None,
    }
}

fn perms(list: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
    list.iter()
        .map(|(a, w)| (a.to_string(), vec![w.to_string()]))
        .collect()
}

#[test]
fn rows_name_the_apps_and_read_the_choice() {
    let p = perms(&[
        ("com.discordapp.Discord", "yes"),
        ("org.example.Sync", "no"),
        ("org.example.Asker", "ask"),
        ("../evil", "yes"),
    ]);
    let apps = [app("com.discordapp.Discord.desktop", "Discord")];
    let r = rows(&p, &apps);
    assert_eq!(r.len(), 3, "{r:?}");
    assert_eq!(r[0]["name"], "Discord");
    assert_eq!(r[0]["icon"], "Discord-icon");
    assert_eq!(r[0]["allowed"], true);
    assert_eq!(r[1]["id"], "org.example.Asker");
    assert_eq!(r[1]["allowed"], true, "ask runs");
    assert_eq!(
        r[2]["name"], "org.example.Sync",
        "an unknown app shows its id"
    );
    assert_eq!(r[2]["allowed"], false);
}

#[tokio::test]
async fn turning_an_app_off_writes_no() {
    let store = Arc::new(FakeStore {
        perms: StdMutex::new(perms(&[("org.example.Sync", "yes")])),
        fail: None,
    });
    let s = BackgroundState::with(store.clone(), vec![]);
    s.apply(Op::SetAllowed {
        app: "org.example.Sync".into(),
        on: false,
    })
    .await
    .unwrap();
    assert_eq!(store.perms.lock().unwrap()["org.example.Sync"], vec!["no"]);
    let snap = s.snapshot().await.unwrap();
    assert_eq!(snap["apps"][0]["allowed"], false);
    let refused = s
        .apply(Op::SetAllowed {
            app: "a b".into(),
            on: true,
        })
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("isn't an app id"), "{refused}");
}

#[tokio::test]
async fn a_store_that_fails_says_why() {
    let store = Arc::new(FakeStore {
        fail: Some("the portal permission store isn't installed (xdg-desktop-portal)".into()),
        ..Default::default()
    });
    let snap = BackgroundState::with(store, vec![])
        .snapshot()
        .await
        .unwrap();
    assert_eq!(snap["apps"], json!([]));
    assert!(snap["error"].as_str().unwrap().contains("isn't installed"));
}
