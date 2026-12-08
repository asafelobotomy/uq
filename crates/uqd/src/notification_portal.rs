//! uQ's Notification portal backend: `org.freedesktop.impl.portal.Notification` beside the
//! Background one (`background.rs`), routed by `Notification=uqd` in `uq-portals.conf`.
//!
//! Flatpak apps (and GLib apps through `GNotification`) send notifications through this portal.
//! uqd hands each to `org.freedesktop.Notifications`, which uQ's shell or noti-fi's notifd
//! serves, in the shape the GTK backend uses (`shape.rs`). A click on the notification or one
//! of its buttons runs the app's action: an exported `app.` action straight through the app's
//! `org.freedesktop.Application`, any other through the portal's `ActionInvoked`, which
//! xdg-desktop-portal passes on to the app.

mod icons;
mod shape;

pub use icons::{IconDir, icon_fd};
pub use shape::{Action, DEFAULT, Shape, Vardict, app_path, bus_name_ok, plain, shape};

use futures_util::StreamExt;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zbus::OwnedVariant;
use zbus::object_server::SignalEmitter;

pub const SERVER: &str = "org.freedesktop.Notifications";
const SERVER_PATH: &str = "/org/freedesktop/Notifications";
/// A call to the notification server or an app must never hold a portal call up for long.
const TIMEOUT: Duration = Duration::from_secs(3);

/// A notification shown for an app.
struct Sent {
    app_id: String,
    id: String,
    notify_id: u32,
    runs: HashMap<String, Action>,
    token: Option<String>,
    icon_file: Option<String>,
}

#[derive(Default)]
struct Book {
    sent: Vec<Sent>,
    icons_made: u64,
}

impl Book {
    fn take(&mut self, f: impl Fn(&Sent) -> bool) -> Option<Sent> {
        let i = self.sent.iter().position(f)?;
        Some(self.sent.swap_remove(i))
    }
}

#[derive(Clone)]
pub struct Forwarder {
    conn: zbus::Connection,
    book: Arc<Mutex<Book>>,
    icons: IconDir,
    warned: Arc<AtomicBool>,
}

impl Forwarder {
    pub fn new(conn: zbus::Connection, icons: IconDir) -> Forwarder {
        Forwarder {
            conn,
            book: Arc::default(),
            icons,
            warned: Arc::default(),
        }
    }

    pub fn iface(&self) -> NotificationIface {
        NotificationIface { fw: self.clone() }
    }

    async fn call<B>(
        &self,
        dest: &str,
        path: &str,
        iface: &str,
        method: &str,
        body: &B,
    ) -> zbus::Result<zbus::Message>
    where
        B: serde::Serialize + zbus::wire::DynamicType + Sync,
    {
        let call = self
            .conn
            .call_method(Some(dest), path, Some(iface), method, body);
        tokio::time::timeout(TIMEOUT, call)
            .await
            .map_err(|_| zbus::Error::Failure(format!("{dest} didn't answer {method}")))?
    }

    async fn close(&self, notify_id: u32) {
        let _ = self
            .call(
                SERVER,
                SERVER_PATH,
                SERVER,
                "CloseNotification",
                &(notify_id,),
            )
            .await;
    }

    fn forget(&self, f: impl Fn(&Sent) -> bool) -> Option<Sent> {
        let sent = self.book.lock().ok()?.take(f)?;
        if let Some(p) = &sent.icon_file {
            self.icons.remove(p);
        }
        Some(sent)
    }

    pub async fn add(&self, app_id: &str, id: &str, n: Vardict) {
        let mut s = shape(app_id, &n);
        let old = self.forget(|x| x.app_id == app_id && x.id == id);
        let mut replaces = old.as_ref().map_or(0, |o| o.notify_id);
        if s.as_new && replaces != 0 {
            self.close(replaces).await;
            replaces = 0;
        }
        let mut icon_file = None;
        if s.icon.is_empty()
            && let Some(fd) = n.get("icon").and_then(icon_fd)
        {
            let name = self.book.lock().map_or(0, |mut b| {
                b.icons_made += 1;
                b.icons_made
            });
            icon_file = self.icons.store(&format!("icon-{name}"), fd);
            s.icon = icon_file.clone().unwrap_or_default();
        }
        let args = (
            "",
            replaces,
            s.icon.as_str(),
            s.summary.as_str(),
            s.body.as_str(),
            &s.actions,
            &s.hints,
            -1i32,
        );
        let notify_id = match self
            .call(SERVER, SERVER_PATH, SERVER, "Notify", &args)
            .await
        {
            Ok(reply) => reply.body().deserialize::<u32>().ok(),
            Err(e) => {
                if !self.warned.swap(true, Ordering::Relaxed) {
                    tracing::warn!(
                        "[NOTIF-001] a notification from {app_id} through the portal: {e}"
                    );
                }
                None
            }
        };
        let Some(notify_id) = notify_id else {
            if let Some(p) = &icon_file {
                self.icons.remove(p);
            }
            return;
        };
        if let Ok(mut b) = self.book.lock() {
            b.sent.push(Sent {
                app_id: app_id.to_string(),
                id: id.to_string(),
                notify_id,
                runs: s.runs,
                token: None,
                icon_file,
            });
        }
    }

    pub async fn remove(&self, app_id: &str, id: &str) {
        if let Some(sent) = self.forget(|x| x.app_id == app_id && x.id == id) {
            self.close(sent.notify_id).await;
        }
    }

    /// Run what `key` stands for in the notification the server calls `notify_id`.
    async fn invoked(&self, emitter: &SignalEmitter<'_>, notify_id: u32, key: &str) {
        let Some(sent) = self.forget(|x| x.notify_id == notify_id) else {
            return;
        };
        let mut platform: HashMap<&str, OwnedVariant> = HashMap::new();
        if let Some(t) = &sent.token {
            for k in ["activation-token", "desktop-startup-id"] {
                platform.insert(k, crate::settings_portal::text(t.as_str()));
            }
        }
        let app = bus_name_ok(&sent.app_id).then(|| app_path(&sent.app_id));
        let Some(action) = sent.runs.get(key) else {
            // A click on a notification that names no action brings the app forward.
            if let (DEFAULT, Some(path)) = (key, &app) {
                let _ = self
                    .call(&sent.app_id, path, APPLICATION, "Activate", &(&platform,))
                    .await;
            }
            return;
        };
        let target: Vec<OwnedVariant> = action.target.iter().cloned().collect();
        let result = match (action.name.strip_prefix("app."), &app) {
            (Some(name), Some(path)) => self
                .call(
                    &sent.app_id,
                    path,
                    APPLICATION,
                    "ActivateAction",
                    &(name, &target, &platform),
                )
                .await
                .map(drop),
            _ => {
                if let Some(path) = &app {
                    let _ = self
                        .call(&sent.app_id, path, APPLICATION, "Activate", &(&platform,))
                        .await;
                }
                NotificationIface::action_invoked(
                    emitter,
                    &sent.app_id,
                    &sent.id,
                    &action.name,
                    target,
                )
                .await
            }
        };
        if let Err(e) = result {
            tracing::warn!(
                "[NOTIF-003] {}'s action {} from a notification: {e}",
                sent.app_id,
                action.name
            );
        }
    }

    /// Follow the notification server's clicks, activation tokens and closes, for as long as
    /// uqd runs. Only the name's current owner is listened to.
    pub async fn follow(self, emitter: SignalEmitter<'static>) {
        let Ok(rule) = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(SERVER)
            .path(SERVER_PATH)
            .build()
        else {
            return;
        };
        let Ok(mut stream) = zbus::MessageStream::for_match_rule(rule, &self.conn, None).await
        else {
            return;
        };
        let Ok(dbus) = zbus::fdo::DBusProxy::new(&self.conn).await else {
            return;
        };
        while let Some(Ok(msg)) = stream.next().await {
            let header = msg.header();
            let Some(member) = header.member().map(|m| m.to_string()) else {
                continue;
            };
            let sender = header.sender().map(|s| s.to_string());
            let owner = match zbus::names::BusName::try_from(SERVER) {
                Ok(name) => dbus.get_name_owner(name).await.ok().map(|o| o.to_string()),
                Err(_) => None,
            };
            if owner.is_none() || owner != sender {
                continue;
            }
            let body = msg.body();
            match member.as_str() {
                "ActivationToken" => {
                    if let Ok((id, token)) = body.deserialize::<(u32, String)>()
                        && let Ok(mut b) = self.book.lock()
                        && let Some(s) = b.sent.iter_mut().find(|s| s.notify_id == id)
                    {
                        s.token = Some(token);
                    }
                }
                "ActionInvoked" => {
                    if let Ok((id, key)) = body.deserialize::<(u32, String)>() {
                        self.invoked(&emitter, id, &key).await;
                    }
                }
                "NotificationClosed" => {
                    if let Ok((id, _reason)) = body.deserialize::<(u32, u32)>() {
                        self.forget(|s| s.notify_id == id);
                    }
                }
                _ => {}
            }
        }
    }
}

const APPLICATION: &str = "org.freedesktop.Application";

pub struct NotificationIface {
    fw: Forwarder,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Notification")]
impl NotificationIface {
    async fn add_notification(&self, app_id: &str, id: &str, notification: Vardict) {
        self.fw.add(app_id, id, notification).await;
    }

    async fn remove_notification(&self, app_id: &str, id: &str) {
        self.fw.remove(app_id, id).await;
    }

    #[zbus(property, name = "SupportedOptions")]
    fn supported_options(&self) -> HashMap<String, OwnedVariant> {
        HashMap::new()
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        2
    }

    #[zbus(signal)]
    pub async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        app_id: &str,
        id: &str,
        action: &str,
        parameter: Vec<OwnedVariant>,
    ) -> zbus::Result<()>;
}

/// Serve the backend on `conn` (the name is taken by `background::serve`), with icons kept in
/// `icons`. A failure is logged; the rest of uqd carries on.
pub async fn serve(conn: &zbus::Connection, icons: std::path::PathBuf) {
    let fw = Forwarder::new(conn.clone(), IconDir::new(icons));
    if let Err(e) = conn
        .object_server()
        .at(crate::background::PATH, fw.iface())
        .await
    {
        tracing::warn!("[START-009] the Notification portal backend: {e}");
        return;
    }
    let emitter = SignalEmitter::from_parts(
        conn.clone(),
        zbus::ObjectPath::from_static_str_unchecked(crate::background::PATH),
    );
    tokio::spawn(fw.follow(emitter));
}

#[cfg(test)]
mod tests;
