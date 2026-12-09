//! uQ's Inhibit portal backend: `org.freedesktop.impl.portal.Inhibit` on
//! `org.freedesktop.impl.portal.desktop.uqd` (packaging/portal/uqd.portal).
//!
//! - `Inhibit` with the idle flag (8) is held in [`IdleHolds`]; the shell reads the list
//!   (`IdleInhibitors` and `IdleInhibitorsChanged` on `org.uq.Desktop1`) and keeps its idle
//!   inhibitor on while it isn't empty, so no idle stage (dim, lock, screens off, suspend) runs.
//! - The suspend flag (4) takes a logind `sleep` inhibitor in `block` mode, held until the app
//!   lets go.
//! - Logout and user switch (1, 2) have nothing in uQ to hold off; they are accepted and ignored.
//!
//! Each inhibition lives at the request handle xdg-desktop-portal gives (an
//! `org.freedesktop.impl.portal.Request`); its `Close` ends it.
//!
//! `CreateMonitor` exports an `org.freedesktop.impl.portal.Session` at the session handle and
//! reports `screensaver-active` (the session's lock, logind's `LockedHint`, which the bridge
//! sets) and `session-state` 1 (running: uQ never asks apps before logging out) in
//! `StateChanged`, at the start and at each lock and unlock.

mod logind;

pub use logind::Logind;

use crate::background::PATH;
use crate::service::Event;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{broadcast, watch};
use zbus::object_server::{ObjectServer, SignalEmitter};
use zbus::wire::{OwnedFd, OwnedObjectPath};
use zbus::OwnedVariant;

const FLAG_SUSPEND: u32 = 4;
const FLAG_IDLE: u32 = 8;
/// `session-state`: running.
const RUNNING: u32 = 1;
/// xdg-desktop-portal looks a monitor's session up only once `CreateMonitor` has answered, and
/// drops a `StateChanged` for a session it doesn't know yet.
const FIRST_STATE_AFTER: Duration = Duration::from_millis(500);

/// The apps holding off idle, by request handle. Clones share one list.
#[derive(Clone)]
pub struct IdleHolds {
    held: Arc<Mutex<BTreeMap<String, String>>>,
    events: broadcast::Sender<Event>,
}

impl IdleHolds {
    pub fn new(events: broadcast::Sender<Event>) -> Self {
        IdleHolds {
            held: Arc::default(),
            events,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, String>> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The apps holding off idle, each once, sorted; "" for an app outside a sandbox.
    pub fn apps(&self) -> Vec<String> {
        apps_of(&self.lock())
    }

    pub fn hold(&self, handle: &str, app_id: &str) {
        let mut held = self.lock();
        held.insert(handle.to_owned(), app_id.to_owned());
        let _ = self
            .events
            .send(Event::IdleInhibitorsChanged(apps_of(&held)));
    }

    pub fn release(&self, handle: &str) {
        let mut held = self.lock();
        if held.remove(handle).is_some() {
            let _ = self
                .events
                .send(Event::IdleInhibitorsChanged(apps_of(&held)));
        }
    }
}

fn apps_of(held: &BTreeMap<String, String>) -> Vec<String> {
    let set: BTreeSet<&String> = held.values().collect();
    set.into_iter().cloned().collect()
}

/// The open monitors' session handles.
type Monitors = Arc<Mutex<BTreeSet<String>>>;

pub struct InhibitIface {
    idle: IdleHolds,
    logind: Logind,
    locked: watch::Receiver<bool>,
    monitors: Monitors,
}

impl InhibitIface {
    /// `locked` is the session's lock state ([`Logind::follow_lock`] keeps it).
    pub fn new(idle: IdleHolds, logind: Logind, locked: watch::Receiver<bool>) -> Self {
        InhibitIface {
            idle,
            logind,
            locked,
            monitors: Arc::default(),
        }
    }
}

/// The `StateChanged` vardict for a lock state.
pub fn state(locked: bool) -> BTreeMap<String, OwnedVariant> {
    BTreeMap::from([
        (
            "screensaver-active".to_owned(),
            OwnedVariant::from(locked),
        ),
        (
            "session-state".to_owned(),
            OwnedVariant::from(RUNNING),
        ),
    ])
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Inhibit")]
impl InhibitIface {
    async fn inhibit(
        &self,
        handle: OwnedObjectPath,
        app_id: &str,
        _window: &str,
        flags: u32,
        options: BTreeMap<String, OwnedVariant>,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> zbus::fdo::Result<()> {
        let reason = options
            .get("reason")
            .and_then(|v| <&str>::try_from(&**v).ok())
            .unwrap_or("")
            .to_owned();
        let sleep = if flags & FLAG_SUSPEND != 0 {
            self.logind.block_sleep(app_id, &reason).await
        } else {
            None
        };
        let idle = (flags & FLAG_IDLE != 0).then(|| self.idle.clone());
        if let Some(idle) = &idle {
            idle.hold(handle.as_str(), app_id);
        }
        tracing::debug!("inhibit portal: {app_id} holds flags {flags}");
        let request = Held {
            handle: handle.clone(),
            idle,
            _sleep: sleep,
        };
        server.at(&handle, request).await?;
        Ok(())
    }

    async fn create_monitor(
        &self,
        _handle: OwnedObjectPath,
        session_handle: OwnedObjectPath,
        _app_id: &str,
        _window: &str,
        #[zbus(object_server)] server: &ObjectServer,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> zbus::fdo::Result<u32> {
        let session = Monitor {
            handle: session_handle.clone(),
            monitors: self.monitors.clone(),
        };
        server.at(&session_handle, session).await?;
        self.monitors
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(session_handle.to_string());
        let emitter = emitter.into_owned();
        let locked = self.locked.clone();
        tokio::spawn(async move {
            tokio::time::sleep(FIRST_STATE_AFTER).await;
            let now = *locked.borrow();
            let _ = InhibitIface::state_changed(&emitter, session_handle, state(now)).await;
        });
        Ok(0)
    }

    /// uQ never sends the "query end" state, so there is nothing to answer.
    async fn query_end_response(&self, _session_handle: OwnedObjectPath) {}

    #[zbus(signal)]
    pub async fn state_changed(
        emitter: &SignalEmitter<'_>,
        session_handle: OwnedObjectPath,
        state: BTreeMap<String, OwnedVariant>,
    ) -> zbus::Result<()>;
}

/// One inhibition, at its request handle. Dropping it (on `Close`) lets go.
struct Held {
    handle: OwnedObjectPath,
    idle: Option<IdleHolds>,
    _sleep: Option<OwnedFd>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(idle) = &self.idle {
            idle.release(self.handle.as_str());
        }
    }
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Request")]
impl Held {
    async fn close(&self, #[zbus(object_server)] server: &ObjectServer) {
        let _ = server.remove::<Held, _>(&self.handle).await;
    }
}

/// One `CreateMonitor` session, at its session handle.
struct Monitor {
    handle: OwnedObjectPath,
    monitors: Monitors,
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.monitors
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(self.handle.as_str());
    }
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Session")]
impl Monitor {
    async fn close(&self, #[zbus(object_server)] server: &ObjectServer) {
        let _ = server.remove::<Monitor, _>(&self.handle).await;
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

/// Send `StateChanged` to every open monitor each time the lock state changes.
async fn tell_monitors(
    iface: zbus::object_server::InterfaceRef<InhibitIface>,
    mut locked: watch::Receiver<bool>,
    monitors: Monitors,
) {
    while locked.changed().await.is_ok() {
        let now = *locked.borrow_and_update();
        let open: Vec<OwnedObjectPath> = monitors
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter_map(|h| OwnedObjectPath::try_from(h.as_str()).ok())
            .collect();
        for handle in open {
            let _ = InhibitIface::state_changed(iface.signal_emitter(), handle, state(now)).await;
        }
    }
}

/// Serve the backend on `conn`. The caller owns the portal name (the Background backend takes
/// it). A failure is logged; the rest of uqd carries on.
pub async fn serve(conn: &zbus::Connection, iface: InhibitIface) {
    let locked = iface.locked.clone();
    let monitors = iface.monitors.clone();
    if let Err(e) = conn.object_server().at(PATH, iface).await {
        tracing::warn!("[START-010] the Inhibit portal backend: {e}");
        return;
    }
    if let Ok(iface) = conn
        .object_server()
        .interface::<_, InhibitIface>(PATH)
        .await
    {
        tokio::spawn(tell_monitors(iface, locked, monitors));
    }
}

#[cfg(test)]
mod tests;
