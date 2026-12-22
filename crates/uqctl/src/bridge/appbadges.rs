//! What apps say about themselves for their bar tab: a count (unread messages), how far a job
//! has got, and "look at me". They send it as the `com.canonical.Unity.LauncherEntry` signal
//! `Update(app_uri, properties)`, which Telegram, Thunderbird, qBittorrent, Chromium apps, Dolphin
//! and others already do for other docks.
//!
//! The shell gets one `Badges` event with every app that has something to show:
//! `{"<desktop id>": {"count": 3, "progress": 0.4, "urgent": true}}`. An app that leaves the bus
//! takes its badge with it. Anything on the bus can send the signal, so ids and values are
//! checked and the number of apps kept is limited.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZero;

use futures_util::StreamExt;
use serde_json::{Map, Value, json};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use zbus::fdo::DBusProxy;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, MatchRule, MessageStream, message};

use super::protocol::Outbound;

const INTERFACE: &str = "com.canonical.Unity.LauncherEntry";
const MAX_APPS: usize = 64;
/// At most this often: a copy can report its progress hundreds of times a second.
const EVERY: std::time::Duration = std::time::Duration::from_millis(250);

/// What one app said, with who said it.
#[derive(Debug, Default, Clone, PartialEq)]
struct Entry {
    sender: String,
    count: i64,
    count_visible: bool,
    progress: f64,
    progress_visible: bool,
    urgent: bool,
}

impl Entry {
    /// Apps send only what changed.
    fn merge(&mut self, props: &HashMap<String, OwnedValue>) {
        for (key, v) in props {
            match key.as_str() {
                "count" => self.count = whole(v).unwrap_or(0),
                "count-visible" => self.count_visible = bool::try_from(v).unwrap_or(false),
                "progress" => self.progress = f64::try_from(v).unwrap_or(0.0),
                "progress-visible" => self.progress_visible = bool::try_from(v).unwrap_or(false),
                "urgent" => self.urgent = bool::try_from(v).unwrap_or(false),
                _ => {}
            }
        }
    }

    fn json(&self) -> Option<Value> {
        let mut o = Map::new();
        if self.count_visible && self.count > 0 {
            o.insert("count".into(), json!(self.count.min(99_999)));
        }
        if self.progress_visible && self.progress.is_finite() {
            // Two decimals: a bar a few hundred pixels wide shows no more, and equal states
            // aren't sent again.
            let p = (self.progress.clamp(0.0, 1.0) * 100.0).round() / 100.0;
            o.insert("progress".into(), json!(p));
        }
        if self.urgent {
            o.insert("urgent".into(), json!(true));
        }
        (!o.is_empty()).then_some(Value::Object(o))
    }
}

/// The count comes as whatever integer type the app's toolkit picked.
fn whole(v: &OwnedValue) -> Option<i64> {
    i64::try_from(v)
        .ok()
        .or_else(|| i32::try_from(v).ok().map(i64::from))
        .or_else(|| u32::try_from(v).ok().map(i64::from))
        .or_else(|| u64::try_from(v).ok().and_then(|n| i64::try_from(n).ok()))
}

/// `application://org.telegram.desktop.desktop` -> `org.telegram.desktop`.
fn app_id(uri: &str) -> Option<String> {
    let id = uri.strip_prefix("application://")?;
    let id = id.strip_suffix(".desktop").unwrap_or(id);
    let ok = (1..=200).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+@".contains(&b));
    ok.then(|| id.to_string())
}

#[derive(Debug, Default)]
struct Badges(BTreeMap<String, Entry>);

impl Badges {
    fn update(&mut self, sender: &str, uri: &str, props: &HashMap<String, OwnedValue>) {
        let Some(id) = app_id(uri) else { return };
        if !self.0.contains_key(&id) && self.0.len() >= MAX_APPS {
            return;
        }
        let e = self.0.entry(id).or_default();
        if e.sender != sender {
            // A new process of the app starts from nothing.
            *e = Entry {
                sender: sender.to_string(),
                ..Entry::default()
            };
        }
        e.merge(props);
    }

    fn gone(&mut self, sender: &str) {
        self.0.retain(|_, e| e.sender != sender);
    }

    fn json(&self) -> Value {
        Value::Object(
            self.0
                .iter()
                .filter_map(|(id, e)| Some((id.clone(), e.json()?)))
                .collect(),
        )
    }
}

fn read(msg: &message::Message) -> Option<(String, String, HashMap<String, OwnedValue>)> {
    let sender = msg.header().sender()?.to_string();
    let (uri, props) = msg
        .body()
        .deserialize::<(String, HashMap<String, OwnedValue>)>()
        .ok()?;
    Some((sender, uri, props))
}

/// Emit the badges whenever they change, until `stop` is cancelled.
pub async fn watch(conn: Connection, tx: mpsc::Sender<Outbound>, stop: CancellationToken) {
    let rule = MatchRule::builder()
        .msg_type(message::Type::Signal)
        .interface(INTERFACE)
        .member("Update")
        .build();
    let Ok(rule) = rule else { return };
    let Ok(mut updates) = MessageStream::for_match_rule(rule, &conn, NonZero::new(64)).await else {
        return;
    };
    let Ok(proxy) = DBusProxy::new(&conn).await else {
        return;
    };
    // A name that is left has "" as its new owner: only departures are sent to us.
    let Ok(mut left) = proxy.receive_name_owner_changed_with_args(&[(2, "")]).await else {
        return;
    };
    let mut badges = Badges::default();
    let mut sent = json!({});
    let mut tick = tokio::time::interval(EVERY);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut dirty = false;
    loop {
        tokio::select! {
            _ = stop.cancelled() => return,
            m = updates.next() => match m {
                Some(Ok(m)) => {
                    if let Some((sender, uri, props)) = read(&m) {
                        badges.update(&sender, &uri, &props);
                        dirty = true;
                    }
                }
                Some(Err(_)) => {}
                None => return,
            },
            n = left.next() => match n {
                Some(n) => {
                    if let Ok(a) = n.args() {
                        badges.gone(a.name().as_str());
                        dirty = true;
                    }
                }
                None => return,
            },
            _ = tick.tick(), if dirty => {
                dirty = false;
                let now = badges.json();
                if now == sent {
                    continue;
                }
                let out = Outbound::Event { event: "Badges".into(), data: now.clone() };
                let ok = tokio::select! {
                    _ = stop.cancelled() => return,
                    r = tx.send(out) => r.is_ok(),
                };
                if !ok {
                    return;
                }
                sent = now;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use uq_core::test_bus::{connect, private_bus};
    use zbus::zvariant::Value as V;

    fn props(list: &[(&str, V<'_>)]) -> HashMap<String, OwnedValue> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.try_to_owned().unwrap()))
            .collect()
    }

    #[test]
    fn ids_are_desktop_ids_only() {
        assert_eq!(
            app_id("application://org.telegram.desktop.desktop").as_deref(),
            Some("org.telegram.desktop")
        );
        assert_eq!(app_id("application://kyko").as_deref(), Some("kyko"));
        for bad in [
            "firefox.desktop",
            "application://",
            "application://../a",
            "application://a b",
        ] {
            assert_eq!(app_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn updates_merge_and_hidden_values_stay_hidden() {
        let mut b = Badges::default();
        let uri = "application://chat.desktop";
        b.update(":1.1", uri, &props(&[("count", V::I64(3))]));
        assert_eq!(b.json(), json!({}));
        b.update(":1.1", uri, &props(&[("count-visible", V::Bool(true))]));
        assert_eq!(b.json(), json!({"chat": {"count": 3}}));
        b.update(
            ":1.1",
            uri,
            &props(&[
                ("count", V::I32(0)),
                ("progress", V::F64(1.7)),
                ("progress-visible", V::Bool(true)),
                ("urgent", V::Bool(true)),
            ]),
        );
        assert_eq!(b.json(), json!({"chat": {"progress": 1.0, "urgent": true}}));
        // Another process of the app: what the first one said is gone.
        b.update(":1.2", uri, &props(&[("count", V::U32(1))]));
        assert_eq!(b.json(), json!({}));
        b.gone(":1.2");
        assert!(b.0.is_empty());
    }

    #[test]
    fn a_flood_of_apps_is_cut_off() {
        let mut b = Badges::default();
        for i in 0..200 {
            b.update(":1.1", &format!("application://a{i}"), &props(&[]));
        }
        assert_eq!(b.0.len(), MAX_APPS);
    }

    #[tokio::test]
    async fn signals_become_events_and_a_closed_app_takes_its_badge_along() {
        let bus = private_bus();
        let (watcher, app) = (connect(&bus).await, connect(&bus).await);
        let (tx, mut rx) = mpsc::channel(8);
        let stop = CancellationToken::new();
        let task = tokio::spawn(watch(watcher, tx, stop.clone()));
        let mut next = async || match tokio::time::timeout(Duration::from_secs(5), rx.recv()).await
        {
            Ok(Some(Outbound::Event { data, .. })) => Some(data),
            _ => None,
        };
        // The watch may not be listening yet: say it until it is heard.
        let talk = {
            let app = app.clone();
            tokio::spawn(async move {
                let p = HashMap::from([("count", V::I64(7)), ("count-visible", V::Bool(true))]);
                loop {
                    app.emit_signal(
                        None::<&str>,
                        "/com/canonical/unity/launcherentry/1",
                        INTERFACE,
                        "Update",
                        &("application://chat.desktop", &p),
                    )
                    .await
                    .unwrap();
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            })
        };
        assert_eq!(next().await, Some(json!({"chat": {"count": 7}})));
        talk.abort();
        let _ = talk.await;
        app.close().await.unwrap();
        assert_eq!(next().await, Some(json!({})));
        stop.cancel();
        task.await.unwrap();
    }
}
