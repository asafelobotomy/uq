//! The Notification portal backend over a private bus, against a fake notification server and a
//! fake app: what reaches the server, and what a click on the notification runs.

use futures_util::StreamExt;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uq_core::test_bus::private_bus;
use zbus::{OwnedVariant, Variant};

const IFACE: &str = "org.freedesktop.impl.portal.Notification";
const PATH: &str = "/org/freedesktop/portal/desktop";
const SERVER_PATH: &str = "/org/freedesktop/Notifications";

type Hints = HashMap<String, OwnedVariant>;

#[derive(Debug, Clone)]
struct Notified {
    app_name: String,
    replaces: u32,
    icon: String,
    summary: String,
    actions: Vec<String>,
    hints: Hints,
}

#[derive(Default, Clone)]
struct Server {
    notified: Arc<Mutex<Vec<Notified>>>,
    closed: Arc<Mutex<Vec<u32>>>,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Server {
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        _body: String,
        actions: Vec<String>,
        hints: Hints,
        _timeout: i32,
    ) -> u32 {
        let mut n = self.notified.lock().unwrap();
        n.push(Notified {
            app_name,
            replaces: replaces_id,
            icon: app_icon,
            summary,
            actions,
            hints,
        });
        if replaces_id != 0 {
            replaces_id
        } else {
            100 + n.len() as u32
        }
    }

    async fn close_notification(&self, id: u32) {
        self.closed.lock().unwrap().push(id);
    }
}

#[derive(Default, Clone)]
struct App {
    calls: Arc<Mutex<Vec<String>>>,
}

#[zbus::interface(name = "org.freedesktop.Application")]
impl App {
    async fn activate_action(
        &self,
        name: String,
        parameter: Vec<OwnedVariant>,
        platform: HashMap<String, OwnedVariant>,
    ) {
        let target = parameter
            .first()
            .and_then(|v| String::try_from(v.clone()).ok())
            .unwrap_or_default();
        let token = platform
            .get("activation-token")
            .and_then(|v| String::try_from(v.clone()).ok())
            .unwrap_or_default();
        self.calls
            .lock()
            .unwrap()
            .push(format!("action {name} {target} {token}"));
    }

    async fn activate(&self, _platform: HashMap<String, OwnedVariant>) {
        self.calls.lock().unwrap().push("activate".into());
    }
}

async fn until<T>(what: &str, f: impl Fn() -> Option<T>) -> T {
    for _ in 0..200 {
        if let Some(v) = f() {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out waiting for {what}");
}

fn button(
    label: &str,
    action: &str,
    target: Option<&str>,
) -> HashMap<&'static str, Variant<'static>> {
    let mut b = HashMap::from([
        ("label", Variant::from(label.to_string())),
        ("action", Variant::from(action.to_string())),
    ]);
    if let Some(t) = target {
        b.insert("target", Variant::from(t.to_string()));
    }
    b
}

#[tokio::test]
async fn forwards_in_the_gtk_shape_and_runs_actions() {
    let bus = private_bus();
    let connect = || zbus::connection::Builder::address(bus.address.as_str());
    let server = Server::default();
    let server_conn = connect()
        .name("org.freedesktop.Notifications")
        .serve_at(SERVER_PATH, server.clone())
        .build()
        .await
        .unwrap();
    let app = App::default();
    let _app_conn = connect()
        .name("org.example.Mail")
        .serve_at("/org/example/Mail", app.clone())
        .build()
        .await
        .unwrap();
    let uqd = connect().build().await.unwrap();
    let icons = tempfile::tempdir().unwrap();
    uqd::notification_portal::serve(&uqd, icons.path().join("icons")).await;
    // Let the forwarder's signal subscription reach the bus.
    tokio::time::sleep(Duration::from_millis(200)).await;

    let client = connect().build().await.unwrap();
    let proxy = zbus::Proxy::new(&client, uqd.unique_name().unwrap().to_owned(), PATH, IFACE)
        .await
        .unwrap();
    let mut invoked = proxy.receive_signal("ActionInvoked").await.unwrap();
    let version: u32 = proxy.get_property("version").await.unwrap();
    assert_eq!(version, 2);

    let mail: HashMap<&str, Variant<'_>> = HashMap::from([
        ("title", Variant::from("New mail")),
        ("body", Variant::from("From Ada")),
        ("priority", Variant::from("high")),
        ("default-action", Variant::from("app.open")),
        (
            "buttons",
            Variant::from(vec![
                button("Reply", "app.reply", Some("thread-1")),
                button("Archive", "archive", None),
            ]),
        ),
    ]);
    let _: () = proxy
        .call("AddNotification", &("org.example.Mail", "m1", &mail))
        .await
        .unwrap();
    let first = server.notified.lock().unwrap()[0].clone();
    assert_eq!(first.app_name, "");
    assert_eq!(first.replaces, 0);
    assert_eq!(first.summary, "New mail");
    assert_eq!(
        first.actions,
        ["default", "", "button-0", "Reply", "button-1", "Archive"]
    );
    assert_eq!(
        String::try_from(first.hints["desktop-entry"].clone()).unwrap(),
        "org.example.Mail"
    );
    assert_eq!(u8::try_from(first.hints["urgency"].clone()).unwrap(), 1);

    // The same id again updates it in place.
    let _: () = proxy
        .call("AddNotification", &("org.example.Mail", "m1", &mail))
        .await
        .unwrap();
    assert_eq!(server.notified.lock().unwrap()[1].replaces, 101);

    // Another program's signal is not the server's: ignored.
    let stranger = connect().build().await.unwrap();
    stranger
        .emit_signal(
            None::<()>,
            SERVER_PATH,
            "org.freedesktop.Notifications",
            "ActionInvoked",
            &(101u32, "button-0"),
        )
        .await
        .unwrap();
    // An exported action runs in the app, with the activation token.
    let emit = |member: &'static str, body: (u32, &'static str)| {
        let c = server_conn.clone();
        async move {
            c.emit_signal(
                None::<()>,
                SERVER_PATH,
                "org.freedesktop.Notifications",
                member,
                &body,
            )
            .await
            .unwrap()
        }
    };
    emit("ActivationToken", (101, "token-1")).await;
    emit("ActionInvoked", (101, "button-0")).await;
    let calls = until("ActivateAction", || {
        let c = app.calls.lock().unwrap().clone();
        (!c.is_empty()).then_some(c)
    })
    .await;
    assert_eq!(calls, ["action reply thread-1 token-1"]);

    // Any other action goes back through the portal, and the app is brought forward.
    let _: () = proxy
        .call("AddNotification", &("org.example.Mail", "m2", &mail))
        .await
        .unwrap();
    emit("ActionInvoked", (103, "button-1")).await;
    let msg = tokio::time::timeout(Duration::from_secs(5), invoked.next())
        .await
        .unwrap()
        .unwrap();
    let (app_id, id, action, parameter): (String, String, String, Vec<OwnedVariant>) =
        msg.body().deserialize().unwrap();
    assert_eq!(
        (app_id.as_str(), id.as_str(), action.as_str()),
        ("org.example.Mail", "m2", "archive")
    );
    assert!(parameter.is_empty());
    until("Activate", || {
        app.calls
            .lock()
            .unwrap()
            .contains(&"activate".to_string())
            .then_some(())
    })
    .await;

    // Withdrawn: closed on the server.
    let _: () = proxy
        .call("AddNotification", &("org.example.Mail", "m3", &mail))
        .await
        .unwrap();
    let _: () = proxy
        .call("RemoveNotification", &("org.example.Mail", "m3"))
        .await
        .unwrap();
    assert_eq!(*server.closed.lock().unwrap(), [104]);
}

#[tokio::test]
async fn an_icon_given_as_a_file_is_passed_as_a_path() {
    let bus = private_bus();
    let connect = || zbus::connection::Builder::address(bus.address.as_str());
    let server = Server::default();
    let _server_conn = connect()
        .name("org.freedesktop.Notifications")
        .serve_at(SERVER_PATH, server.clone())
        .build()
        .await
        .unwrap();
    let uqd = connect().build().await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    uqd::notification_portal::serve(&uqd, dir.path().join("icons")).await;
    let client = connect().build().await.unwrap();
    let proxy = zbus::Proxy::new(&client, uqd.unique_name().unwrap().to_owned(), PATH, IFACE)
        .await
        .unwrap();

    let png = dir.path().join("icon.png");
    std::fs::write(&png, b"\x89PNG not really").unwrap();
    let file = std::fs::File::open(&png).unwrap();
    let fd = zbus::Fd::from(std::os::fd::AsFd::as_fd(&file));
    let n: HashMap<&str, Variant<'_>> = HashMap::from([
        ("title", Variant::from("Done")),
        (
            "icon",
            Variant::from(("file-descriptor", Variant::from(fd))),
        ),
    ]);
    let _: () = proxy
        .call("AddNotification", &("org.example.Build", "b1", &n))
        .await
        .unwrap();
    let icon = server.notified.lock().unwrap()[0].icon.clone();
    assert!(
        icon.starts_with(dir.path().join("icons").to_str().unwrap()),
        "{icon}"
    );
    assert_eq!(std::fs::read(&icon).unwrap(), b"\x89PNG not really");
    let _: () = proxy
        .call("RemoveNotification", &("org.example.Build", "b1"))
        .await
        .unwrap();
    assert!(!std::path::Path::new(&icon).exists());
}
