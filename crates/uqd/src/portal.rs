//! The Documents portal check at login.
//!
//! Browsers and Electron apps on Wayland hand a dragged file over through the Documents portal
//! (`application/vnd.portal.filetransfer`), and Qt and KDE apps (Dolphin among them) read it
//! from there, without falling back to the plain file path when the portal gives nothing. So a
//! Documents portal that doesn't start makes every file dragged out of such an app drop as
//! nothing (scripts/electron-dnd-live.sh shows both cases). Asking it for its mount point starts
//! it if it isn't running; a failure is logged as START-005 for Settings › Problems.

use std::time::Duration;

/// How long after login to ask: the session's D-Bus activation environment is set by then.
const DELAY: Duration = Duration::from_secs(20);

/// Ask the Documents portal for its mount point once, after [`DELAY`].
pub async fn check(conn: zbus::Connection) {
    tokio::time::sleep(DELAY).await;
    if let Err(e) = answers(&conn).await {
        tracing::warn!(
            "[START-005] the Documents portal isn't working ({e}); files dragged out of browsers \
             and Electron apps won't drop into Dolphin and other KDE apps"
        );
    }
}

/// Whether the Documents portal on `conn`'s bus answers `GetMountPoint` (starting it if needed).
pub async fn answers(conn: &zbus::Connection) -> zbus::Result<()> {
    let reply = conn
        .call_method(
            Some("org.freedesktop.portal.Documents"),
            "/org/freedesktop/portal/documents",
            Some("org.freedesktop.portal.Documents"),
            "GetMountPoint",
            &(),
        )
        .await?;
    // The answer is a byte string (a path); only that it came matters.
    let _: Vec<u8> = reply.body().deserialize()?;
    Ok(())
}
