//! Where the Settings portal's values come from: uqd's own state, and gsettings.

use super::{GNOME_SCHEMAS, Look, Portal, listed_line, monitor_line, rgb};
use crate::dbus::SharedDesktop;
use crate::service::{Desktop, Event};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncBufReadExt;
use tokio::sync::broadcast::error::RecvError;
use uq_core::theme::Variant;
use zbus::object_server::SignalEmitter;

/// How long a `gsettings monitor` that ended waits before it is started again.
const RESTART: Duration = Duration::from_secs(30);

/// The look as rendered: the variant and accent in `tokens.json` (the saved theme when that
/// can't be read), and Reduce motion.
pub fn current_look(d: &Desktop) -> Look {
    let tokens = std::fs::read_to_string(d.paths().theme_dir.join("tokens.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .unwrap_or_default();
    let dark = match tokens["variant"].as_str() {
        Some(v) => v == "dark",
        None => d.get_theme().1 == Variant::Dark,
    };
    Look {
        dark,
        accent: tokens["colors"]["accent"].as_str().and_then(rgb),
        reduce_motion: d.settings().ui.reduce_motion,
    }
}

/// Follow the theme, Reduce motion and profiles (which change both) for as long as uqd runs.
pub async fn follow_desktop(shared: SharedDesktop, portal: Portal) {
    let mut rx = shared.lock().await.subscribe();
    loop {
        match rx.recv().await {
            Ok(
                Event::ThemeChanged { .. } | Event::SettingsChanged(_) | Event::ProfileChanged(_),
            )
            | Err(RecvError::Lagged(_)) => {}
            Ok(_) => continue,
            Err(RecvError::Closed) => return,
        }
        let look = current_look(&*shared.lock().await);
        portal.put_look(&look).await;
    }
}

/// Every key of the GNOME schemas, from `gsettings list-recursively`.
pub async fn load_gsettings(gsettings: &Path, portal: &Portal) {
    for schema in GNOME_SCHEMAS {
        let Ok(out) = tokio::process::Command::new(gsettings)
            .args(["list-recursively", schema])
            .stderr(Stdio::null())
            .output()
            .await
        else {
            tracing::debug!("settings portal: no gsettings; GNOME settings left out");
            return;
        };
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some((s, key, value)) = listed_line(line)
                && s == schema
            {
                portal.put(schema, key, value).await;
            }
        }
    }
}

/// Changes to `schema`'s keys, from `gsettings monitor`, for as long as uqd runs.
pub async fn follow_gsettings(gsettings: PathBuf, schema: &'static str, portal: Portal) {
    loop {
        let Ok(mut child) = tokio::process::Command::new(&gsettings)
            .args(["monitor", schema])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
        else {
            return;
        };
        if let Some(out) = child.stdout.take() {
            let mut lines = tokio::io::BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some((key, value)) = monitor_line(&line) {
                    portal.put(schema, key, value).await;
                }
            }
        }
        let _ = child.wait().await;
        tracing::debug!("settings portal: gsettings monitor {schema} ended; again in {RESTART:?}");
        tokio::time::sleep(RESTART).await;
    }
}

/// Serve the backend on `conn` (the name is taken by `background::serve`), filled from
/// `shared` and `gsettings`, and keep it up to date. A failure is logged; the rest of uqd
/// carries on.
pub async fn serve(conn: &zbus::Connection, shared: SharedDesktop, gsettings: PathBuf) {
    let portal = Portal::default();
    portal.put_look(&current_look(&*shared.lock().await)).await;
    load_gsettings(&gsettings, &portal).await;
    if let Err(e) = conn
        .object_server()
        .at(crate::background::PATH, portal.iface())
        .await
    {
        tracing::warn!("[START-008] the Settings portal backend: {e}");
        return;
    }
    let emitter = SignalEmitter::from_parts(
        conn.clone(),
        zbus::ObjectPath::from_static_str_unchecked(crate::background::PATH),
    );
    let portal = portal.with_emitter(emitter);
    tokio::spawn(follow_desktop(shared, portal.clone()));
    for schema in GNOME_SCHEMAS {
        tokio::spawn(follow_gsettings(gsettings.clone(), schema, portal.clone()));
    }
}
