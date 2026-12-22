//! What the buttons on uqd's notifications do: open a Settings page, run a problem's fix
//! (uq_core::diag::fix), start a service again, copy a crash report or a command. How it went is
//! said in a notification too, since the button is all the person sees of it.

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use uq_core::diag::{Code, Registry, crash, fix, services};
use uq_core::paths::Paths;

use super::{Note, Notifier, SessionNotifier};

pub const SERVER: &str = "org.freedesktop.Notifications";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Open this Settings page.
    Page(String),
    /// Run the fix of this problem code.
    Fix(String),
    /// Start this service of the person's (or, `system`, the computer's) again.
    Start { unit: String, system: bool },
    /// Copy the report on this crash.
    Report(String),
    /// Copy this, to paste into a terminal.
    Copy(String),
}

/// `text` without the backticks a list marks commands with.
pub fn plain(text: &str) -> String {
    text.replace('`', "")
}

/// The notification for a problem logged under `c`, by `who` when that isn't uQ.
pub fn note_for(c: &Code) -> Note {
    let r = &c.remedy;
    let body = if r.runs() { &c.means } else { &c.fix };
    let mut n = Note::problem(&c.title, plain(body));
    if r.runs() {
        n = n.button(r.label(), Act::Fix(c.id.clone()));
    }
    if let Some(cmd) = &r.command {
        n = n.button("Copy command", Act::Copy(cmd.clone()));
    }
    if let Some(p) = &c.page {
        n = n.button("Open settings", Act::Page(p.clone()));
    }
    n
}

fn state_dir() -> PathBuf {
    Paths::from_env()
        .state_file
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn open_page(page: &str) -> Result<(), String> {
    uq_core::diag::report::run("uqctl", &["settings", page])
        .map(drop)
        .ok_or_else(|| "Settings couldn't be opened".into())
}

/// Do it. `Ok` has what to say about it, `None` when what happened speaks for itself.
fn perform(act: &Act, reg: &Registry, state_dir: &Path) -> Result<Option<Note>, String> {
    match act {
        Act::Page(p) => open_page(p).map(|()| None),
        Act::Fix(id) => {
            let c = reg.get(id).ok_or("that problem isn't known any more")?;
            if c.remedy.ask.is_some() {
                // Settings asks first.
                return open_page("problems").map(|()| None);
            }
            fix::fix(c, state_dir)?;
            let body = format!(
                "{}: done. If the problem comes back, Settings › Problems has more.",
                c.remedy.label()
            );
            Ok(Some(Note::new(&c.title, body)))
        }
        Act::Start { unit, system } => {
            services::start_again(unit, *system)?;
            Ok(Some(Note::new(
                format!("Starting {} again", unit.trim_end_matches(".service")),
                "If it stops once more, you are told again.",
            )))
        }
        Act::Report(id) => {
            let c =
                crash::find(&crash::Dirs::from_env(), id).ok_or("that crash is no longer there")?;
            let text = std::fs::read_to_string(c.report_path())
                .map_err(|e| format!("the report couldn't be read: {e}"))?;
            fix::copy(&text)?;
            Ok(Some(Note::new(
                "Report copied",
                "Paste it into an issue or a message. Window titles and names are already taken out.",
            )))
        }
        Act::Copy(command) => {
            fix::copy(command)?;
            Ok(Some(Note::new(
                "Command copied",
                format!("Paste it into a terminal: {command}"),
            )))
        }
    }
}

/// Do what a button says and tell how it went.
pub async fn press(act: Act, notifier: &dyn Notifier) {
    let done =
        tokio::task::spawn_blocking(move || perform(&act, &Registry::installed(), &state_dir()))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
    let note = match done {
        Ok(None) => return,
        Ok(Some(n)) => n,
        Err(e) => {
            tracing::warn!("[NOTIF-004] a notification's button: {e}");
            Note::problem("That didn't work", e)
        }
    };
    notifier.tell(note).await;
}

/// Follow the notification server's answers until the connection ends. Returns once they are
/// followed.
pub async fn listen(n: SessionNotifier) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SERVER)
        .path("/org/freedesktop/Notifications")
        .build();
    let stream = match rule {
        Ok(r) => zbus::MessageStream::for_match_rule(r, &n.conn, None).await,
        Err(e) => Err(e),
    };
    let mut stream = match stream {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("[NOTIF-004] the buttons on uQ's notifications won't work: {e}");
            return;
        }
    };
    tokio::spawn(async move {
        while let Some(Ok(msg)) = stream.next().await {
            if !from_server(&n.conn, &msg).await {
                continue;
            }
            let header = msg.header();
            let body = msg.body();
            match header.member().map(|m| m.as_str()) {
                Some("ActionInvoked") => {
                    let Ok((id, key)) = body.deserialize::<(u32, String)>() else {
                        continue;
                    };
                    if let Some(act) = chosen(&n, id, &key) {
                        let n = n.clone();
                        tokio::spawn(async move { press(act, &n).await });
                    }
                }
                Some("NotificationClosed") => {
                    if let Ok((id, _)) = body.deserialize::<(u32, u32)>()
                        && let Ok(mut o) = n.offers.lock()
                    {
                        o.retain(|(i, _)| *i != id);
                    }
                }
                _ => {}
            }
        }
    });
}

/// What button `key` of notification `id` does. Each is pushed once.
fn chosen(n: &SessionNotifier, id: u32, key: &str) -> Option<Act> {
    let mut o = n.offers.lock().ok()?;
    let at = o.iter().position(|(i, _)| *i == id)?;
    let act = o[at].1.iter().find(|(k, _)| k == key)?.1.clone();
    o.remove(at);
    Some(act)
}

/// Whether the program that owns the notification name sent it: another could push a button.
async fn from_server(conn: &zbus::Connection, msg: &zbus::Message) -> bool {
    let Some(sender) = msg.header().sender().map(|s| s.to_string()) else {
        return false;
    };
    let (Ok(dbus), Ok(name)) = (
        zbus::fdo::DBusProxy::new(conn).await,
        zbus::names::BusName::try_from(SERVER),
    ) else {
        return false;
    };
    dbus.get_name_owner(name)
        .await
        .is_ok_and(|o| o.as_str() == sender)
}
