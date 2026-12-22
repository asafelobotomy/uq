//! uqd's notifications over a private bus, against a fake notification server: which buttons
//! reach it, and that only its own word pushes one.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use uq_core::test_bus::private_bus;
use uqd::notify::{Act, Note, Notifier, SessionNotifier};
use zbus::OwnedVariant;

const PATH: &str = "/org/freedesktop/Notifications";
const NAME: &str = "org.freedesktop.Notifications";

type Shown = Arc<Mutex<Vec<(String, Vec<String>)>>>;

struct Server(Shown);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Server {
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        _app: String,
        _replaces: u32,
        _icon: String,
        summary: String,
        _body: String,
        actions: Vec<String>,
        _hints: HashMap<String, OwnedVariant>,
        _timeout: i32,
    ) -> u32 {
        let mut s = self.0.lock().unwrap();
        s.push((summary, actions));
        s.len() as u32
    }
}

async fn shown(s: &Shown, n: usize) -> bool {
    for _ in 0..80 {
        if s.lock().unwrap().len() >= n {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

#[tokio::test]
async fn a_button_does_its_work_once_and_only_for_the_server() {
    let bus = private_bus();
    let connect = || zbus::connection::Builder::address(bus.address.as_str());
    let got = Shown::default();
    let server = connect()
        .name(NAME)
        .serve_at(PATH, Server(got.clone()))
        .build()
        .await
        .unwrap();
    let uqd = SessionNotifier::new(connect().build().await.unwrap());
    // A fix of a code nobody knows: it changes nothing, and says it didn't work.
    let note = Note::problem("It broke", "Why.").button("Fix it", Act::Fix("NOPE-999".into()));
    assert!(uqd.tell(note).await);
    assert_eq!(
        got.lock().unwrap()[0].1,
        ["default", "View", "do-0", "Fix it"]
    );
    let push = |conn: zbus::Connection| async move {
        conn.emit_signal(None::<&str>, PATH, NAME, "ActionInvoked", &(1u32, "do-0"))
            .await
            .unwrap();
    };
    push(connect().build().await.unwrap()).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(got.lock().unwrap().len(), 1, "a stranger pushed the button");
    push(server.clone()).await;
    assert!(shown(&got, 2).await);
    assert_eq!(got.lock().unwrap()[1].0, "That didn't work");
    push(server.clone()).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(got.lock().unwrap().len(), 2, "pushed twice");
}
