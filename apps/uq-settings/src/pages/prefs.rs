//! The logic behind the pages that only flip plain settings: Accessibility, Displays › Night
//! light and Input's pointer options. [`PrefsState`] reads uqd's settings and writes one key at a
//! time (`SetSetting`); plain Rust, tested against the fake uqd. `crate::prefs_model` is the thin
//! QML object around it.

use serde_json::{Value, json};
use tokio::sync::Mutex;
use uq_core::client::DesktopProxy;
use uq_core::settings::EXTRA_KEYS;

use crate::pages::runner::{ORIGIN, PageLogic, parse_json};

/// The keys these pages may send besides [`EXTRA_KEYS`].
const OTHER_KEYS: [&str; 1] = ["ui.reduce_motion"];

#[derive(Debug, Clone)]
pub enum Op {
    Refresh,
    SetSetting { key: String, value: Value },
}

pub struct PrefsState {
    conn: zbus::Connection,
    write: Mutex<()>,
}

impl PrefsState {
    pub fn new(conn: zbus::Connection) -> Self {
        Self {
            conn,
            write: Mutex::new(()),
        }
    }
}

/// The zoom shortcuts as they are bound now, for the page's hint: `[{label, keys}]`, keys ""
/// when the shortcut is off or has none.
fn zoom_keys(list: &Value) -> Vec<Value> {
    ["uq.zoom.in", "uq.zoom.out", "uq.zoom.reset"]
        .iter()
        .filter_map(|id| {
            let b = list["binds"].as_array()?.iter().find(|b| b["id"] == *id)?;
            let on = b["enabled"] != json!(false);
            let keys = b["combo_text"].as_str().filter(|_| on).unwrap_or("");
            Some(json!({ "label": b["label"], "keys": keys }))
        })
        .collect()
}

impl PageLogic for PrefsState {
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
            Op::SetSetting { key, value } => {
                if !EXTRA_KEYS.contains(&key.as_str()) && !OTHER_KEYS.contains(&key.as_str()) {
                    return Err(zbus::Error::Failure(format!("unknown setting {key:?}")));
                }
                let proxy = DesktopProxy::new(&self.conn).await?;
                proxy.set_setting(&key, &value.to_string(), ORIGIN).await
            }
        }
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        let settings = parse_json(&proxy.get_settings().await?)?;
        // The shortcut hint is a nicety: without it the page still edits the settings.
        let binds = match proxy.list_binds().await {
            Ok(text) => parse_json(&text).unwrap_or_else(|_| json!({})),
            Err(_) => json!({}),
        };
        Ok(json!({
            "night": settings["night"],
            "a11y": settings["a11y"],
            "pointer": settings["pointer"],
            "reduce_motion": settings["ui"]["reduce_motion"] == json!(true),
            "has_location": !settings["weather_location"].is_null(),
            "zoom_keys": zoom_keys(&binds),
        }))
    }
}

#[cfg(test)]
mod tests;
