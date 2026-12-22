//! uQ's Background portal backend: `org.freedesktop.impl.portal.Background` on the name
//! `org.freedesktop.impl.portal.desktop.uqd` (packaging/portal/uqd.portal).
//!
//! xdg-desktop-portal only offers apps the Background portal (`RequestBackground`, with its
//! "start me at login" option) when some backend implements this interface, and neither the
//! Hyprland nor the GTK backend does. Without it, a Flatpak app's "Start at login" switch fails
//! on uQ, and so does any app that asks through the portal. With it, xdg-desktop-portal writes
//! the app's file into `~/.config/autostart` (`X-XDP-Autostart`), where uQ's own startup runner
//! starts it and Settings › Startup shows it as the app's request.
//!
//! The backend answers three things:
//! - `GetAppState`: which apps have a window (1) or the focused one (2), from Hyprland's clients.
//!   An app with no window is left out, which xdg-desktop-portal reads as "in the background".
//! - `NotifyBackground`: a Flatpak app is running with no window and has no saved choice. uQ
//!   allows it (saved, so it is asked once) and says so in one notification; the person turns
//!   it off in Settings › Startup › Background, which writes the permission xdg-desktop-portal
//!   then enforces. uQ never answers "forbid" on its own: xdg-desktop-portal kills the app.
//! - `RunningApplicationsChanged`: sent when windows open, close or change focus, so
//!   xdg-desktop-portal looks again.

mod apps;
pub(crate) mod watch;

pub use apps::{Client, app_states, cgroup_app_id, parse_clients};
pub use watch::follow_windows;

use crate::hypr::HyprSocket;
use crate::notify::Notifier;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use zbus::OwnedVariant as OwnedValue;
use zbus::object_server::SignalEmitter;

pub const NAME: &str = "org.freedesktop.impl.portal.desktop.uqd";
pub const PATH: &str = "/org/freedesktop/portal/desktop";

/// `NotifyBackground`'s `result`: 1 allows the app to run in the background, and saves that.
const ALLOW: u32 = 1;
const MAX_NAME_CHARS: usize = 80;

/// Where the window list comes from; tests give a fixed one.
#[async_trait::async_trait]
pub trait Windows: Send + Sync {
    async fn clients(&self) -> Option<Vec<Client>>;
}

#[async_trait::async_trait]
impl Windows for HyprSocket {
    async fn clients(&self) -> Option<Vec<Client>> {
        match self.request("j/clients").await {
            Ok(json) => parse_clients(&json),
            Err(e) => {
                tracing::debug!("background portal: reading the windows: {e}");
                None
            }
        }
    }
}

pub struct BackgroundIface {
    windows: Arc<dyn Windows>,
    notifier: Arc<dyn Notifier>,
    /// Reads `/proc/<pid>/cgroup`; tests give fixed texts.
    cgroup: Arc<dyn Fn(i32) -> Option<String> + Send + Sync>,
    /// The apps already told about in this login.
    told: Mutex<BTreeSet<String>>,
}

impl BackgroundIface {
    pub fn new(windows: Arc<dyn Windows>, notifier: Arc<dyn Notifier>) -> Self {
        Self::with_cgroup(windows, notifier, Arc::new(read_cgroup))
    }

    pub fn with_cgroup(
        windows: Arc<dyn Windows>,
        notifier: Arc<dyn Notifier>,
        cgroup: Arc<dyn Fn(i32) -> Option<String> + Send + Sync>,
    ) -> Self {
        BackgroundIface {
            windows,
            notifier,
            cgroup,
            told: Mutex::new(BTreeSet::new()),
        }
    }
}

fn read_cgroup(pid: i32) -> Option<String> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    Some(text.chars().take(4096).collect())
}

/// The body of the one notification an app gets the first time it runs with no window.
pub fn told_text(name: &str) -> (String, String) {
    let name = uq_core::desktop_entry::clean_display(name, MAX_NAME_CHARS);
    let name = if name.trim().is_empty() {
        "An app".to_string()
    } else {
        name
    };
    (
        format!("{name} is running in the background"),
        "It has no window open and keeps running. To stop it, turn it off in Settings › Startup \
         › Background."
            .to_string(),
    )
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Background")]
impl BackgroundIface {
    async fn get_app_state(&self) -> HashMap<String, OwnedValue> {
        let clients = self.windows.clients().await.unwrap_or_default();
        let cgroup = self.cgroup.clone();
        app_states(&clients, &|pid| cgroup(pid))
            .into_iter()
            .map(|(id, state)| (id, OwnedValue::from(state)))
            .collect()
    }

    async fn notify_background(
        &self,
        _handle: zbus::ObjectPath<'_>,
        app_id: &str,
        name: &str,
    ) -> (u32, HashMap<String, OwnedValue>) {
        let first = self
            .told
            .lock()
            .is_ok_and(|mut t| t.insert(app_id.to_string()));
        if first {
            let (summary, body) = told_text(if name.is_empty() { app_id } else { name });
            self.notifier.notify(&summary, &body).await;
        }
        tracing::info!("background portal: {app_id} runs in the background (allowed)");
        let results = HashMap::from([("result".to_string(), OwnedValue::from(ALLOW))]);
        (0, results)
    }

    /// Deprecated in the spec; xdg-desktop-portal 1.19 and later write the file themselves.
    /// Older ones are answered "not enabled" rather than with a file uQ didn't check.
    async fn enable_autostart(
        &self,
        app_id: &str,
        _enable: bool,
        _commandline: Vec<String>,
        _flags: u32,
    ) -> bool {
        tracing::info!("background portal: EnableAutostart for {app_id} (not supported)");
        false
    }

    #[zbus(signal)]
    pub async fn running_applications_changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

/// Serve the backend on `conn` under [`NAME`], and send `RunningApplicationsChanged` as
/// Hyprland's windows change. A failure is logged; the rest of uqd carries on.
pub async fn serve(
    conn: &zbus::Connection,
    iface: BackgroundIface,
    events: Option<std::path::PathBuf>,
) {
    if let Err(e) = conn.object_server().at(PATH, iface).await {
        tracing::warn!("[START-006] the Background portal backend: {e}");
        return;
    }
    if let Err(e) = conn.request_name(NAME).await {
        tracing::warn!("[START-006] the Background portal backend's name: {e}");
        return;
    }
    let Some(path) = events else { return };
    let Ok(iface) = conn
        .object_server()
        .interface::<_, BackgroundIface>(PATH)
        .await
    else {
        return;
    };
    tokio::spawn(follow_windows(path, move || {
        let iface = iface.clone();
        async move {
            let _ = BackgroundIface::running_applications_changed(iface.signal_emitter()).await;
        }
    }));
}

#[cfg(test)]
mod tests;
