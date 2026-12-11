//! Finding the desktop's logind session, for the bridge and uqd. Both run in user services,
//! outside any session scope.

use std::os::unix::fs::MetadataExt;
use zbus::Connection;
use zbus::wire::OwnedObjectPath;

pub const DEST: &str = "org.freedesktop.login1";
pub const PATH: &str = "/org/freedesktop/login1";
pub const MANAGER: &str = "org.freedesktop.login1.Manager";
pub const SESSION: &str = "org.freedesktop.login1.Session";
pub const USER: &str = "org.freedesktop.login1.User";

/// Our session. A user service is outside any session scope, so the pid lookup usually fails;
/// then the user's display session (logind's pick of the graphical session); then
/// `XDG_SESSION_ID`, which may be missing or stale.
pub async fn find_session(
    conn: &Connection,
    uid: Option<u32>,
    xdg_id: Option<String>,
) -> Option<OwnedObjectPath> {
    let by_pid = conn
        .call_method(
            Some(DEST),
            PATH,
            Some(MANAGER),
            "GetSessionByPID",
            &(std::process::id(),),
        )
        .await;
    if let Ok(p) = by_pid.and_then(|m| m.body().deserialize::<OwnedObjectPath>()) {
        return Some(p);
    }
    if let Some(uid) = uid
        && let Some(p) = display_session(conn, uid).await
    {
        return Some(p);
    }
    let id = xdg_id.filter(|s| !s.is_empty())?;
    let reply = conn
        .call_method(Some(DEST), PATH, Some(MANAGER), "GetSession", &(id,))
        .await
        .ok()?;
    reply.body().deserialize::<OwnedObjectPath>().ok()
}

/// The `Display` session of user `uid`, if logind has one ("/" means none).
async fn display_session(conn: &Connection, uid: u32) -> Option<OwnedObjectPath> {
    let reply = conn
        .call_method(Some(DEST), PATH, Some(MANAGER), "GetUser", &(uid,))
        .await
        .ok()?;
    let user = reply.body().deserialize::<OwnedObjectPath>().ok()?;
    let props = zbus::fdo::PropertiesProxy::builder(conn)
        .destination(DEST)
        .path(user)
        .build()
        .await
        .ok()?;
    let iface = zbus::names::InterfaceName::from_static_str(USER).ok()?;
    let value = props.get(iface, "Display").await.ok()?;
    let (_id, path) = <(String, OwnedObjectPath)>::try_from(value).ok()?;
    (path.as_str() != "/").then_some(path)
}

/// Our uid: the owner of `/proc/self`.
pub fn own_uid() -> Option<u32> {
    std::fs::metadata("/proc/self").ok().map(|m| m.uid())
}
