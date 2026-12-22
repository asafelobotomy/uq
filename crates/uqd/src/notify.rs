//! Desktop notifications for the few things uqd says on its own, with buttons that do something
//! about it ([`acts`]).

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use zbus::wire::Variant as Value;

pub mod acts;

pub use acts::Act;

/// A notification must never wedge uqd (it holds the desktop lock while it waits).
const TIMEOUT: Duration = Duration::from_secs(3);
/// The most notifications whose buttons are remembered.
const REMEMBERED: usize = 64;
/// The action a notification server runs for the notification itself (noti-fi: its View button).
const VIEW: &str = "default";

/// What a notification says and offers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Note {
    pub summary: String,
    pub body: String,
    /// Critical, and shown until it is dismissed.
    pub urgent: bool,
    /// What opens for a closer look.
    pub view: Option<Act>,
    pub buttons: Vec<(String, Act)>,
}

impl Note {
    pub fn new(summary: impl Into<String>, body: impl Into<String>) -> Note {
        Note {
            summary: summary.into(),
            body: body.into(),
            ..Note::default()
        }
    }

    /// About a problem: Settings › Problems is where to look.
    pub fn problem(summary: impl Into<String>, body: impl Into<String>) -> Note {
        Note {
            view: Some(Act::Page("problems".into())),
            ..Note::new(summary, body)
        }
    }

    pub fn button(mut self, label: impl Into<String>, act: Act) -> Note {
        self.buttons.push((label.into(), act));
        self
    }

    /// `[key, label, …]` as the notification server takes them, and what each key does.
    fn actions(&self) -> (Vec<String>, Vec<(String, Act)>) {
        let view = self
            .view
            .iter()
            .map(|a| (VIEW.to_string(), "View".to_string(), a));
        let buttons = self
            .buttons
            .iter()
            .enumerate()
            .map(|(i, (label, a))| (format!("do-{i}"), label.clone(), a));
        let mut wire = Vec::new();
        let mut acts = Vec::new();
        for (key, label, act) in view.chain(buttons) {
            wire.extend([key.clone(), label]);
            acts.push((key, act.clone()));
        }
        (wire, acts)
    }
}

#[async_trait]
pub trait Notifier: Send + Sync {
    /// Whether it was delivered.
    async fn tell(&self, note: Note) -> bool;

    async fn notify(&self, summary: &str, body: &str) -> bool {
        self.tell(Note::new(summary, body)).await
    }
}

/// Says nothing: tests, a dev session, and the daemon before it has a bus connection.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoNotifier;

#[async_trait]
impl Notifier for NoNotifier {
    async fn tell(&self, _note: Note) -> bool {
        true
    }
}

/// The buttons of the notifications on show, by the server's id.
type Offers = Arc<Mutex<Vec<(u32, Vec<(String, Act)>)>>>;

/// `org.freedesktop.Notifications.Notify` on the session bus. Made only in `main.rs`.
#[derive(Debug, Clone)]
pub struct SessionNotifier {
    conn: zbus::Connection,
    offers: Offers,
    /// Set once the server's answers are listened to.
    listening: Arc<OnceLock<()>>,
}

impl SessionNotifier {
    pub fn new(conn: zbus::Connection) -> Self {
        SessionNotifier {
            conn,
            offers: Offers::default(),
            listening: Arc::default(),
        }
    }

    /// The notification's id.
    async fn send(&self, note: &Note, actions: &[String]) -> Option<u32> {
        let mut hints = HashMap::new();
        let (icon, timeout_ms) = if note.urgent {
            hints.insert("urgency", Value::from(2u8));
            ("drive-harddisk", 0i32)
        } else if note.buttons.is_empty() {
            ("preferences-desktop-display", 8000)
        } else {
            // Long enough to read it and reach the button.
            ("dialog-warning", 20_000)
        };
        let args = (
            "uQ",
            0u32,
            icon,
            note.summary.as_str(),
            note.body.as_str(),
            actions,
            hints,
            timeout_ms,
        );
        let call = self.conn.call_method(
            Some(acts::SERVER),
            "/org/freedesktop/Notifications",
            Some(acts::SERVER),
            "Notify",
            &args,
        );
        match tokio::time::timeout(TIMEOUT, call).await {
            Ok(Ok(r)) => return Some(r.body().deserialize::<u32>().unwrap_or(0)),
            Ok(Err(e)) => tracing::warn!("[NOTIF-001] sending a notification: {e}"),
            Err(_) => tracing::warn!("[NOTIF-001] sending a notification: no answer"),
        }
        None
    }

    fn remember(&self, id: u32, acts: Vec<(String, Act)>) {
        if let Ok(mut o) = self.offers.lock() {
            if o.len() >= REMEMBERED {
                o.remove(0);
            }
            o.push((id, acts));
        }
    }
}

#[async_trait]
impl Notifier for SessionNotifier {
    async fn tell(&self, note: Note) -> bool {
        let (wire, acts) = note.actions();
        if !acts.is_empty() && self.listening.set(()).is_ok() {
            acts::listen(self.clone()).await;
        }
        let Some(id) = self.send(&note, &wire).await else {
            return false;
        };
        if !acts.is_empty() {
            self.remember(id, acts);
        }
        true
    }
}

/// Remembers what it was asked to say.
#[cfg(test)]
#[derive(Debug, Default)]
pub struct RecordingNotifier {
    pub sent: std::sync::Mutex<Vec<(String, String)>>,
    pub urgent: std::sync::Mutex<Vec<(String, String)>>,
    /// All of them, whole.
    pub notes: std::sync::Mutex<Vec<Note>>,
    /// Nothing gets through.
    pub down: std::sync::atomic::AtomicBool,
}

#[cfg(test)]
#[async_trait]
impl Notifier for RecordingNotifier {
    async fn tell(&self, note: Note) -> bool {
        if self.down.load(std::sync::atomic::Ordering::SeqCst) {
            return false;
        }
        let to = if note.urgent {
            &self.urgent
        } else {
            &self.sent
        };
        to.lock()
            .unwrap()
            .push((note.summary.clone(), note.body.clone()));
        self.notes.lock().unwrap().push(note);
        true
    }
}

#[cfg(test)]
#[path = "notify_tests.rs"]
mod tests;
