//! logind on the system bus, for the Inhibit backend: a `sleep` inhibitor per request that asks
//! to hold off suspend, and the session's `LockedHint`.

use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::{Mutex, watch};
use uq_core::logind::{DEST, MANAGER, PATH, SESSION, find_session, own_uid};
use zbus::Connection;
use zbus::wire::OwnedFd;

/// logind on the system bus, or on the bus at an address (tests). Clones share one connection.
#[derive(Clone, Default)]
pub struct Logind {
    address: Option<String>,
    conn: Arc<Mutex<Option<Connection>>>,
}

impl Logind {
    pub fn at(address: impl Into<String>) -> Self {
        Logind {
            address: Some(address.into()),
            conn: Arc::default(),
        }
    }

    async fn connect(&self) -> Option<Connection> {
        let mut slot = self.conn.lock().await;
        if let Some(c) = slot.as_ref() {
            return Some(c.clone());
        }
        let made = match &self.address {
            None => Connection::system().await,
            Some(a) => zbus::connection::Builder::address(a.as_str()).build().await,
        };
        match made {
            Ok(c) => {
                *slot = Some(c.clone());
                Some(c)
            }
            Err(e) => {
                tracing::debug!("inhibit portal: the system bus: {e}");
                None
            }
        }
    }

    /// A `sleep` inhibitor in `block` mode for `who`; suspend waits until the fd is closed.
    /// None when logind refuses or can't be reached.
    pub async fn block_sleep(&self, who: &str, why: &str) -> Option<OwnedFd> {
        let conn = self.connect().await?;
        let who = if who.is_empty() { "uqd" } else { who };
        let reply = conn
            .call_method(
                Some(DEST),
                PATH,
                Some(MANAGER),
                "Inhibit",
                &("sleep", who, why, "block"),
            )
            .await;
        match reply.and_then(|m| m.body().deserialize::<OwnedFd>()) {
            Ok(fd) => Some(fd),
            Err(e) => {
                tracing::info!("inhibit portal: logind refused a sleep inhibitor for {who}: {e}");
                None
            }
        }
    }

    /// Keep `locked` at the session's `LockedHint` for as long as logind is there. Without a
    /// session it stays false.
    pub async fn follow_lock(&self, locked: watch::Sender<bool>) {
        let Some(conn) = self.connect().await else {
            return;
        };
        let xdg_id = std::env::var("XDG_SESSION_ID").ok();
        let Some(path) = find_session(&conn, own_uid(), xdg_id).await else {
            tracing::debug!("inhibit portal: no logind session to read the lock from");
            return;
        };
        let Ok(proxy) = zbus::Proxy::new(&conn, DEST, path, SESSION).await else {
            return;
        };
        let mut changes = proxy.receive_property_changed::<bool>("LockedHint").await;
        if let Ok(now) = proxy.get_property::<bool>("LockedHint").await {
            locked.send_replace(now);
        }
        while let Some(change) = changes.next().await {
            if let Ok(now) = change.get().await {
                locked.send_if_modified(|old| std::mem::replace(old, now) != now);
            }
        }
    }
}
