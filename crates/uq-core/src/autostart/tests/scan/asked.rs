//! Entries an app asked for through the Background portal (`X-XDP-Autostart`) or as a Flatpak
//! (`X-Flatpak`).

use super::*;

const APP_FILE: &str = "[Desktop Entry]\nType=Application\nName=Chat\nIcon=chat-icon\n\
                        Exec=/usr/bin/chat --tray %U\n";

fn with_apps(found: Found, apps: &dyn Fn(&str) -> Option<(PathBuf, String)>) -> Resolved {
    let mut r = resolve(
        &[found],
        &Autostart::default(),
        &Compat::default(),
        apps,
        &|_| true,
    );
    assert_eq!(r.len(), 1, "{r:?}");
    r.remove(0)
}

fn chat_app(id: &str) -> Option<(PathBuf, String)> {
    (id == "org.example.Chat.desktop").then(|| {
        (
            "/usr/share/applications/org.example.Chat.desktop".into(),
            APP_FILE.into(),
        )
    })
}

fn run_argv(r: &Resolved) -> Vec<String> {
    match &r.plan {
        Plan::Run { argv, .. } => argv.clone(),
        p => panic!("not run: {p:?}"),
    }
}

#[test]
fn portal_file_with_exec_is_the_apps_and_runs_its_command() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-XDP-Autostart=org.example.Chat\n\
                Exec=chat --background\n";
    let r = with_apps(user("org.example.Chat.desktop", text), &chat_app);
    assert_eq!(r.source, Source::App);
    assert!(r.enabled && r.can_toggle);
    assert_eq!(run_argv(&r), s(&["chat", "--background"]));
    // The portal writes no icon: the app's own file gives it.
    assert_eq!(r.icon.as_deref(), Some("chat-icon"));
}

#[test]
fn flatpak_file_is_the_apps() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-Flatpak=org.example.Chat\n\
                Exec=flatpak run --command=chat org.example.Chat\n";
    let r = with_apps(user("org.example.Chat.desktop", text), &|_| None);
    assert_eq!(r.source, Source::App);
    assert_eq!(
        run_argv(&r),
        s(&["flatpak", "run", "--command=chat", "org.example.Chat"])
    );
}

#[test]
fn portal_file_without_exec_uses_the_apps_own_command() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-XDP-Autostart=org.example.Chat\n";
    let r = with_apps(user("org.example.Chat.desktop", text), &chat_app);
    assert_eq!(run_argv(&r), s(&["/usr/bin/chat", "--tray"]));
    // Without the app installed there is nothing to run.
    let r = with_apps(user("org.example.Chat.desktop", text), &|_| None);
    assert_eq!(r.plan, Plan::Skip("Not installed"));
}

#[test]
fn portal_file_for_a_dbus_app_is_activated() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-XDP-Autostart=org.example.Chat\n\
                DBusActivatable=true\n";
    let r = with_apps(user("org.example.Chat.desktop", text), &chat_app);
    assert_eq!(
        run_argv(&r),
        s(&["gapplication", "launch", "org.example.Chat"])
    );
}

#[test]
fn the_users_off_survives_the_app_asking_again() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-XDP-Autostart=org.example.Chat\n\
                Exec=chat\n";
    // uQ keeps the choice in its own settings, so a rewritten file stays off.
    let r = resolve(
        &[user("org.example.Chat.desktop", text)],
        &off("org.example.Chat.desktop"),
        &Compat::default(),
        &chat_app,
        &|_| true,
    );
    assert_eq!(r[0].plan, Plan::Off);
    assert_eq!(r[0].source, Source::App);
}

#[test]
fn a_hidden_portal_file_stays_off_and_odd_ids_are_ignored() {
    let text = "[Desktop Entry]\nType=Application\nName=Chat\nX-XDP-Autostart=org.example.Chat\n\
                Hidden=true\n";
    let r = with_apps(user("org.example.Chat.desktop", text), &chat_app);
    assert_eq!(
        r.plan,
        Plan::Skip("Turned off by a file in your autostart folder")
    );
    let text = "[Desktop Entry]\nType=Application\nName=X\nX-XDP-Autostart=../x\nExec=x\n";
    let r = with_apps(user("x.desktop", text), &chat_app);
    assert_eq!(r.source, Source::Yours);
}
