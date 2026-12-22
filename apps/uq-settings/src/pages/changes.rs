//! Which settings aren't at their default, for **Highlight changed settings**: every page's rows
//! at once, from uqd's state against [`State::default`]. [`ChangesState`] is plain Rust, tested
//! against the fake uqd; `crate::changes_model` is the QML object around it.
//!
//! The state is `{highlight, changed: {<settingId>: <what the default is, or "">}, pages: [<page
//! id>]}`. A row put to its default by hand isn't changed, whether the file then says so or says
//! nothing: "Use default" and choosing the same value look the same to the person.

mod table;

use serde_json::{Map, Value, json};
use tokio::sync::Mutex;
use uq_core::client::DesktopProxy;
use uq_core::settings::provenance::{self, NullSource};
use uq_core::settings::{SECTION_DOMAINS, SETTING_KEYS};
use uq_core::state::State;

use crate::pages::look;
use crate::pages::runner::{ORIGIN, PageLogic, parse_json, patch_section};
use crate::registry;
use table::{ROWS, Row};

const HIGHLIGHT: &str = "ui.highlight_changed";
/// The sections read on top of `GetSettings`, which has every other one's values.
const SECTIONS: [&str; 3] = ["layouts", "compat", "autostart"];

#[derive(Debug, Clone)]
pub enum Op {
    Refresh,
    /// Put the row with this `settingId` back to its default.
    Reset {
        id: String,
    },
    /// Turn the highlighting on or off.
    SetHighlight {
        on: bool,
    },
}

pub struct ChangesState {
    conn: zbus::Connection,
    write: Mutex<()>,
}

impl ChangesState {
    pub fn new(conn: zbus::Connection) -> Self {
        Self {
            conn,
            write: Mutex::new(()),
        }
    }
}

/// `doc` at the dotted `key`; `Null` when there is nothing there.
fn at<'a>(doc: &'a Value, key: &str) -> &'a Value {
    key.split('.')
        .try_fold(doc, |v, part| v.get(part))
        .unwrap_or(&Value::Null)
}

/// Every key's value in one document, as [`table::Row::keys`] names them.
fn document(
    mut settings: Value,
    sections: [Value; 3],
    theme: &str,
    variant: &str,
    schedule: Value,
) -> Value {
    for (name, section) in SECTIONS.iter().zip(sections) {
        settings[*name] = section;
    }
    settings["theme"] = json!(theme);
    settings["variant"] = json!(variant);
    settings["schedule"] = schedule;
    settings
}

/// The document of a new user's state.
pub fn defaults() -> Value {
    let d = State::default();
    document(
        serde_json::to_value(&d.settings).expect("settings serialise"),
        SECTIONS.map(|s| d.section(s).expect("a known section")),
        &d.theme,
        d.variant.as_str(),
        serde_json::to_value(&d.schedule).expect("the schedule serialises"),
    )
}

/// What applies when `key` holds nothing, where uQ knows it: the Look page's table, and off for
/// the startup options, which are left out of the file at their default.
fn unset_means(key: &str) -> Value {
    match key {
        "autostart.retry" | "autostart.restore" => json!(false),
        "autostart.stagger" => json!(0),
        _ => at(&look::defaults(), key).clone(),
    }
}

fn effective(doc: &Value, key: &str) -> Value {
    match at(doc, key) {
        Value::Null => unset_means(key),
        v => v.clone(),
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

/// Whether `row` differs from a new user's.
fn is_changed(row: &Row, now: &Value, default: &Value) -> bool {
    // With a schedule, light and dark follow the time of day, not a choice.
    if row.id == "variant" && !same(at(now, "schedule"), at(default, "schedule")) {
        return false;
    }
    row.keys
        .iter()
        .any(|k| !same(&effective(now, k), &effective(default, k)))
}

fn plural(n: u64, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// A row's default in a few words ("On", "5 minutes", "The theme's"), or "" when it takes more
/// than that (a list, several options at once, whatever the device does).
fn default_text(row: &Row, default: &Value) -> String {
    let [key] = row.keys else {
        return String::new();
    };
    let v = effective(default, key);
    match (&v, *key) {
        (Value::Null, k) if k.starts_with("idle.") || k == "pointer.hide_after" => "Never".into(),
        (Value::Null, k) => {
            let theme = provenance::OPTIONS
                .iter()
                .any(|o| o.key == k && o.null_source == NullSource::Theme);
            if theme { "The theme's" } else { "" }.into()
        }
        (Value::Bool(on), _) => if *on { "On" } else { "Off" }.into(),
        (Value::Number(n), k) if k.starts_with("idle.") => match n.as_u64() {
            Some(s) if s >= 60 && s % 60 == 0 => plural(s / 60, "minute"),
            Some(s) => plural(s, "second"),
            None => String::new(),
        },
        (Value::Number(n), "night.temperature") => format!("{n} K"),
        (Value::Number(n), "sounds.volume") => format!("{n}%"),
        (Value::Number(n), "a11y.zoom") => format!("{n}×"),
        (Value::Number(n), "look.dim_strength") => {
            format!("{}%", (n.as_f64().unwrap_or(0.0) * 100.0).round())
        }
        (Value::Number(n), _) => n.as_f64().map(|f| f.to_string()).unwrap_or_default(),
        (Value::String(s), k) => words(k, s),
        _ => String::new(),
    }
}

/// A stored word as the pages say it.
fn words(key: &str, s: &str) -> String {
    match (key, s) {
        ("shell.date_format", "uk") => "Day first".into(),
        ("shell.temp_unit", _) => "Celsius".into(),
        ("shell.esc_close", "twice") => "Press Esc twice".into(),
        (k, "none") if k.starts_with("corners.") => "Nothing".into(),
        ("shell.edge_style", _) => "An icon tab".into(),
        ("notif.backend", _) => "Automatic".into(),
        ("ui.print_action", _) => "An area".into(),
        ("night.schedule", _) => "Sunset to sunrise".into(),
        ("sounds.pack", _) => "uQ".into(),
        ("mouse.accel_profile", _) => "The device's own".into(),
        // Names the page shows another way: say only that it changed.
        ("schedule" | "appearance.accent" | "appearance.qt_style", _) => String::new(),
        ("look.window_animation" | "look.workspace_animation", _) => String::new(),
        _ => {
            let text = s.replace(['_', '-'], " ");
            let mut chars = text.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
    }
}

/// `{highlight, changed, pages}` for the document `now`.
pub fn changes(now: &Value) -> Value {
    let default = defaults();
    let mut changed = Map::new();
    for row in ROWS.iter().filter(|r| is_changed(r, now, &default)) {
        changed.insert(row.id.into(), Value::from(default_text(row, &default)));
    }
    let pages: Vec<&str> = registry::core_pages()
        .iter()
        .filter(|p| p.settings.iter().any(|s| changed.contains_key(s.id)))
        .map(|p| p.id)
        .collect();
    json!({
        "highlight": at(now, HIGHLIGHT) != &json!(false),
        "changed": changed,
        "pages": pages,
    })
}

/// Set `path` in `section` to its default, or take it out where the default says nothing.
fn put_default(section: &mut Map<String, Value>, path: &str, value: &Value) {
    let Some((head, rest)) = path.split_once('.') else {
        match value {
            Value::Null => section.remove(path),
            v => section.insert(path.into(), v.clone()),
        };
        return;
    };
    // Nothing stored under `head`: already the default.
    if let Some(inner) = section.get_mut(head).and_then(Value::as_object_mut) {
        put_default(inner, rest, value);
    }
}

async fn reset(proxy: &DesktopProxy<'_>, row: &Row) -> zbus::Result<()> {
    let default = defaults();
    let value = |key: &str| at(&default, key).clone();
    // Keys of one section go back in one write, so the history has one entry to undo.
    if let Some((domain, _)) = row.keys[0]
        .split_once('.')
        .filter(|(d, _)| SECTION_DOMAINS.contains(d) && !SETTING_KEYS.contains(&row.keys[0]))
    {
        return patch_section(proxy, domain, |section| {
            for key in row.keys {
                let path = key.split_once('.').map_or(*key, |(_, p)| p);
                put_default(section, path, &value(key));
            }
            Ok(())
        })
        .await;
    }
    for key in row.keys {
        match *key {
            "theme" | "variant" => {
                let (theme, variant) = proxy.get_theme().await?;
                let pick = |k: &str, now: String| {
                    if k == *key {
                        value(k).as_str().unwrap_or_default().to_string()
                    } else {
                        now
                    }
                };
                proxy
                    .set_theme(&pick("theme", theme), &pick("variant", variant), ORIGIN)
                    .await?;
            }
            "schedule" => {
                proxy.set_schedule(&value(key).to_string(), ORIGIN).await?;
            }
            key => {
                proxy
                    .set_setting(key, &value(key).to_string(), ORIGIN)
                    .await?;
            }
        }
    }
    Ok(())
}

impl PageLogic for ChangesState {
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
            Op::Reset { id } => {
                let Some(row) = table::find(&id) else {
                    return Err(zbus::Error::Failure(format!("unknown setting {id:?}")));
                };
                reset(&DesktopProxy::new(&self.conn).await?, row).await
            }
            Op::SetHighlight { on } => {
                DesktopProxy::new(&self.conn)
                    .await?
                    .set_setting(HIGHLIGHT, &json!(on).to_string(), ORIGIN)
                    .await
            }
        }
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        let settings = parse_json(&proxy.get_settings().await?)?;
        let mut sections = [Value::Null, Value::Null, Value::Null];
        for (slot, name) in sections.iter_mut().zip(SECTIONS) {
            *slot = parse_json(&proxy.get_section(name).await?)?;
        }
        let (theme, variant) = proxy.get_theme().await?;
        let schedule = parse_json(&proxy.get_schedule().await?)?;
        Ok(changes(&document(
            settings, sections, &theme, &variant, schedule,
        )))
    }
}

#[cfg(test)]
mod tests;
