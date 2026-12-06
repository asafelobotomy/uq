//! Startup › Background: the apps that asked to run in the background (with no window open),
//! and whether each may. The choice lives in xdg-desktop-portal's permission store (table
//! `background`, id `background`, one `yes` or `no` per app id), which the Background portal
//! enforces: an app that may not is refused "start at login" and is stopped when it runs with
//! no window. uqd's Background portal backend answers the first time an app runs in the
//! background (allowed, with one notification); this page changes that later.
//!
//! It talks to the permission store directly, never to uqd. Only Flatpak apps and apps that ask
//! through the portal are listed: other apps don't ask anyone.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use zbus::OwnedVariant;

use crate::desktop_entries::{AppEntry, default_dirs, scan};
use crate::pages::runner::PageLogic;

const TABLE: &str = "background";
const ID: &str = "background";
const MAX_APPS: usize = 200;
const MAX_ID_CHARS: usize = 255;

#[derive(Debug, Clone)]
pub enum Op {
    Refresh,
    /// Let `app` run in the background, or not.
    SetAllowed {
        app: String,
        on: bool,
    },
}

/// The permission store, as this page uses it.
pub trait Store: Send + Sync {
    /// Each app id with its permission words; an empty map when the table doesn't exist yet.
    fn lookup(&self) -> BoxFuture<'_, Result<BTreeMap<String, Vec<String>>, String>>;
    fn set(&self, app: String, allowed: bool) -> BoxFuture<'_, Result<(), String>>;
}

/// `org.freedesktop.impl.portal.PermissionStore` on the session bus.
pub struct BusStore(pub zbus::Connection);

const DEST: &str = "org.freedesktop.impl.portal.PermissionStore";
const PATH: &str = "/org/freedesktop/impl/portal/PermissionStore";

fn plain(e: zbus::Error) -> String {
    match &e {
        zbus::Error::MethodError(name, _, _)
            if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" =>
        {
            "the portal permission store isn't installed (xdg-desktop-portal)".into()
        }
        _ => crate::pages::runner::message(&e),
    }
}

impl Store for BusStore {
    fn lookup(&self) -> BoxFuture<'_, Result<BTreeMap<String, Vec<String>>, String>> {
        Box::pin(async move {
            let reply = self
                .0
                .call_method(Some(DEST), PATH, Some(DEST), "Lookup", &(TABLE, ID))
                .await;
            match reply {
                Ok(m) => {
                    let (perms, _data): (BTreeMap<String, Vec<String>>, OwnedVariant) =
                        m.body().deserialize().map_err(|e| e.to_string())?;
                    Ok(perms)
                }
                // No app has asked yet: the table or the entry doesn't exist.
                Err(zbus::Error::MethodError(name, _, _))
                    if name.as_str() == "org.freedesktop.portal.Error.NotFound" =>
                {
                    Ok(BTreeMap::new())
                }
                Err(e) => Err(plain(e)),
            }
        })
    }

    fn set(&self, app: String, allowed: bool) -> BoxFuture<'_, Result<(), String>> {
        Box::pin(async move {
            let word = if allowed { "yes" } else { "no" };
            self.0
                .call_method(
                    Some(DEST),
                    PATH,
                    Some(DEST),
                    "SetPermission",
                    &(TABLE, true, ID, app.as_str(), vec![word]),
                )
                .await
                .map(|_| ())
                .map_err(plain)
        })
    }
}

/// An app id the page will write: reverse-DNS letters, digits, `.`, `_` and `-`.
pub fn valid_app_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_CHARS
        && !id.starts_with(['.', '-'])
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The page's rows: `{id, name, icon, allowed}`, by name. `apps` names the ids it knows.
pub fn rows(perms: &BTreeMap<String, Vec<String>>, apps: &[AppEntry]) -> Vec<Value> {
    let mut out: Vec<Value> = perms
        .iter()
        .filter(|(id, _)| valid_app_id(id))
        .take(MAX_APPS)
        .map(|(id, words)| {
            let file = format!("{id}.desktop");
            let app = apps.iter().find(|a| a.id == file || a.id == *id);
            let name = app.map_or(id.as_str(), |a| a.name.as_str());
            let icon = app.map_or("", |a| a.icon.as_str());
            // "ask" and anything unknown count as allowed: the portal lets those run.
            let allowed = words.first().map(String::as_str) != Some("no");
            json!({"id": id, "name": name, "icon": icon, "allowed": allowed})
        })
        .collect();
    out.sort_by_key(|r| r["name"].as_str().unwrap_or("").to_lowercase());
    out
}

pub struct BackgroundState {
    store: Arc<dyn Store>,
    dirs: Vec<PathBuf>,
    write: Mutex<()>,
}

impl BackgroundState {
    pub fn new(conn: zbus::Connection) -> Self {
        Self::with(Arc::new(BusStore(conn)), default_dirs())
    }

    pub fn with(store: Arc<dyn Store>, dirs: Vec<PathBuf>) -> Self {
        BackgroundState {
            store,
            dirs,
            write: Mutex::new(()),
        }
    }
}

impl PageLogic for BackgroundState {
    type Op = Op;

    fn refresh() -> Op {
        Op::Refresh
    }

    fn is_refresh(op: &Op) -> bool {
        matches!(op, Op::Refresh)
    }

    fn write_lock(&self) -> &Mutex<()> {
        &self.write
    }

    async fn apply(&self, op: Op) -> zbus::Result<()> {
        match op {
            Op::Refresh => Ok(()),
            Op::SetAllowed { app, on } => {
                if !valid_app_id(&app) {
                    return Err(zbus::Error::Failure(format!("{app:?} isn't an app id")));
                }
                self.store.set(app, on).await.map_err(zbus::Error::Failure)
            }
        }
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let dirs = self.dirs.clone();
        let apps = tokio::task::spawn_blocking(move || scan(&dirs))
            .await
            .unwrap_or_default();
        Ok(match self.store.lookup().await {
            Ok(perms) => json!({"apps": rows(&perms, &apps)}),
            Err(e) => json!({"apps": [], "error": e}),
        })
    }
}
