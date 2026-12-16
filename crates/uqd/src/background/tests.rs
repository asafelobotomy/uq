use super::watch::is_window_event;
use super::*;
use crate::notify::RecordingNotifier;

struct Fixed(Vec<Client>);

#[async_trait::async_trait]
impl Windows for Fixed {
    async fn clients(&self) -> Option<Vec<Client>> {
        Some(self.0.clone())
    }
}

fn client(pid: i32, class: &str, focus: i64) -> Client {
    Client {
        pid,
        class: class.into(),
        focus_history_id: focus,
    }
}

#[test]
fn cgroup_names_the_app() {
    let flatpak = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/\
                   app-flatpak-com.discordapp.Discord-12345.scope\n";
    assert_eq!(
        cgroup_app_id(flatpak).as_deref(),
        Some("com.discordapp.Discord")
    );
    // uQ's own launcher scopes swap dots for `_`: the window class names those apps.
    let uq = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/\
              app-uq-org_example_Chat-0a1b2c3d.scope\n";
    assert_eq!(cgroup_app_id(uq), None);
    let gnome =
        "0::/user.slice/user@1000.service/app.slice/app-gnome-org.gnome.Nautilus-4242.scope";
    assert_eq!(cgroup_app_id(gnome).as_deref(), Some("org.gnome.Nautilus"));
    // A launcher provider's scope (docs/integrating.md): romforge's games.
    let provider = "0::/user.slice/user@1000.service/app.slice/\
                    app-romforge-org.libretro.RetroArch-4242.scope";
    assert_eq!(
        cgroup_app_id(provider).as_deref(),
        Some("org.libretro.RetroArch")
    );
    let service =
        "0::/user.slice/user@1000.service/app.slice/app-org.example.Sync@autostart.service";
    assert_eq!(cgroup_app_id(service).as_deref(), Some("org.example.Sync"));
    for none in [
        "0::/user.slice/user@1000.service/session.slice/uqd.service",
        "0::/user.slice/user@1000.service/app.slice/app-uq-terminal-1234.scope",
        "0::/user.slice/user@1000.service/app.slice/app-flatpak-..%2f-1.scope",
        "",
    ] {
        assert_eq!(cgroup_app_id(none), None, "{none}");
    }
}

#[test]
fn states_come_from_windows_and_cgroups() {
    let clients = parse_clients(
        r#"[{"pid":10,"class":"discord","focusHistoryID":1},
            {"pid":11,"class":"org.example.Chat","focusHistoryID":0},
            {"pid":12,"class":"org.example.Chat","focusHistoryID":2},
            {"class":"weird class!"}]"#,
    )
    .unwrap();
    let cg = |pid: i32| {
        (pid == 10).then(|| "0::/app.slice/app-flatpak-com.discordapp.Discord-9.scope".to_string())
    };
    let s = app_states(&clients, &cg);
    assert_eq!(s.get("com.discordapp.Discord"), Some(&1));
    assert_eq!(s.get("discord"), Some(&1));
    // Focused wins over another open window of the same app.
    assert_eq!(s.get("org.example.Chat"), Some(&2));
    assert_eq!(s.len(), 3, "{s:?}");
    assert_eq!(parse_clients("not json"), None);
}

#[tokio::test]
async fn get_app_state_answers_from_the_windows() {
    let iface = BackgroundIface::with_cgroup(
        Arc::new(Fixed(vec![client(5, "org.example.Chat", 0)])),
        Arc::new(RecordingNotifier::default()),
        Arc::new(|_| None),
    );
    let s = iface.get_app_state().await;
    assert_eq!(u32::try_from(&s["org.example.Chat"]).unwrap(), 2);
}

#[tokio::test]
async fn notify_background_allows_and_tells_once() {
    let notes = Arc::new(RecordingNotifier::default());
    let iface =
        BackgroundIface::with_cgroup(Arc::new(Fixed(vec![])), notes.clone(), Arc::new(|_| None));
    let handle = zbus::ObjectPath::try_from("/org/freedesktop/portal/desktop/x").unwrap();
    for _ in 0..2 {
        let (response, results) = iface
            .notify_background(handle.clone(), "org.example.Chat", "Chat")
            .await;
        assert_eq!(response, 0);
        assert_eq!(
            u32::try_from(&results["result"]).unwrap(),
            1,
            "never forbid"
        );
    }
    let sent = notes.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].0, "Chat is running in the background");
    assert!(sent[0].1.contains("Settings › Startup › Background"));
}

#[test]
fn told_text_cleans_the_name() {
    assert_eq!(
        told_text("Ev\u{202E}il").0,
        "Ev il is running in the background"
    );
    assert_eq!(told_text("  ").0, "An app is running in the background");
}

#[test]
fn window_events_are_the_ones_that_matter() {
    assert!(is_window_event("openwindow>>abc,1,kitty,title"));
    assert!(is_window_event("closewindow>>abc"));
    assert!(is_window_event("activewindowv2>>abc"));
    assert!(!is_window_event("activewindow>>kitty,title"));
    assert!(!is_window_event("workspace>>2"));
}
