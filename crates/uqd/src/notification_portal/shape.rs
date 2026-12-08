//! A portal notification as an `org.freedesktop.Notifications.Notify` call, in the shape
//! xdg-desktop-portal-gtk sends: no app name and the app's id as the `desktop-entry` hint (which
//! noti-fi's notifd and uQ's shell read as "from an app, through the portal"), the priority as
//! `urgency`, a `default` action for a click on the notification, and one action per button.

use std::collections::HashMap;
use zbus::{OwnedVariant, Variant};

pub type Vardict = HashMap<String, OwnedVariant>;

/// The key `Notify` uses for a click on the notification itself.
pub const DEFAULT: &str = "default";
/// More buttons than this are left out; notification servers show three or four.
const MAX_BUTTONS: usize = 8;
const MAX_TEXT: usize = 4096;

/// An action the app asked to run, with its target.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub name: String,
    pub target: Option<OwnedVariant>,
}

#[derive(Debug, PartialEq)]
pub struct Shape {
    pub icon: String,
    pub summary: String,
    pub body: String,
    /// `Notify`'s list: key, label, key, label…
    pub actions: Vec<String>,
    pub hints: HashMap<String, OwnedVariant>,
    /// The action each key runs.
    pub runs: HashMap<String, Action>,
    /// The app asked for a replacement to show as a new notification.
    pub as_new: bool,
}

/// `v` without the variant boxes around it.
fn bare<'a>(v: &'a Variant<'a>) -> &'a Variant<'a> {
    match v {
        Variant::Variant(inner) => bare(inner),
        other => other,
    }
}

fn text_of<'a>(v: &'a Variant<'a>) -> Option<&'a str> {
    match bare(v) {
        Variant::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn get_str<'a>(n: &'a Vardict, key: &str) -> Option<&'a str> {
    n.get(key).and_then(|v| text_of(v))
}

fn clip(s: &str) -> String {
    s.chars().take(MAX_TEXT).collect()
}

/// `markup-body` as plain text: tags dropped, the five XML entities read.
pub fn plain(markup: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in markup.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The icon name or file path in a serialized icon: `'name'`, `('themed', ['a', 'b'])` or
/// `('file', 'path')`. Bytes and file descriptors give nothing, as with the GTK backend; the
/// `desktop-entry` hint still gives the app's icon.
fn icon(v: &Variant<'_>) -> String {
    match bare(v) {
        Variant::Str(s) => s.as_str().to_string(),
        Variant::Structure(st) => match st.fields() {
            [kind, value] => match (text_of(kind), bare(value)) {
                (Some("themed"), Variant::Array(names)) => names
                    .inner()
                    .first()
                    .and_then(text_of)
                    .unwrap_or_default()
                    .to_string(),
                (Some("file"), value) => text_of(value).unwrap_or_default().to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        },
        _ => String::new(),
    }
}

fn owned(v: &Variant<'_>) -> Option<OwnedVariant> {
    bare(v).try_to_owned().ok()
}

/// The `(label, action, target)` of each button that has an action.
fn buttons(v: &Variant<'_>) -> Vec<(String, Action)> {
    let Variant::Array(list) = bare(v) else {
        return Vec::new();
    };
    list.inner()
        .iter()
        .filter_map(|b| {
            let Variant::Dict(d) = bare(b) else {
                return None;
            };
            let mut label = None;
            let mut action = None;
            let mut target = None;
            for (k, v) in d.iter() {
                match text_of(k) {
                    Some("label") => label = text_of(v).map(clip),
                    Some("action") => action = text_of(v).map(str::to_string),
                    Some("target") => target = owned(v),
                    _ => {}
                }
            }
            let name = action.filter(|a| !a.is_empty())?;
            Some((label.unwrap_or_default(), Action { name, target }))
        })
        .take(MAX_BUTTONS)
        .collect()
}

/// `low` is 0, `urgent` 2, anything else 1, as the GTK backend maps it.
fn urgency(priority: Option<&str>) -> u8 {
    match priority {
        Some("low") => 0,
        Some("urgent") => 2,
        _ => 1,
    }
}

pub fn shape(app_id: &str, n: &Vardict) -> Shape {
    let body = match (get_str(n, "body"), get_str(n, "markup-body")) {
        (Some(b), _) => b.to_string(),
        (None, Some(m)) => plain(m),
        (None, None) => String::new(),
    };
    let mut actions = Vec::new();
    let mut runs = HashMap::new();
    if let Some(name) = get_str(n, "default-action").filter(|a| !a.is_empty()) {
        actions.extend([DEFAULT.to_string(), String::new()]);
        let target = n.get("default-action-target").and_then(|v| owned(v));
        runs.insert(
            DEFAULT.to_string(),
            Action {
                name: name.to_string(),
                target,
            },
        );
    }
    if let Some(b) = n.get("buttons") {
        for (i, (label, action)) in buttons(b).into_iter().enumerate() {
            let key = format!("button-{i}");
            actions.extend([key.clone(), label]);
            runs.insert(key, action);
        }
    }
    let mut hints: HashMap<String, OwnedVariant> = HashMap::from([
        ("desktop-entry".into(), crate::settings_portal::text(app_id)),
        (
            "urgency".into(),
            OwnedVariant::from(urgency(get_str(n, "priority"))),
        ),
    ]);
    if let Some(c) = get_str(n, "category") {
        hints.insert("category".into(), crate::settings_portal::text(c));
    }
    let display: Vec<String> = n
        .get("display-hint")
        .and_then(|v| match bare(v) {
            Variant::Array(a) => Some(
                a.inner()
                    .iter()
                    .filter_map(text_of)
                    .map(str::to_string)
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    let has = |h: &str| display.iter().any(|d| d == h);
    if has("transient") {
        hints.insert("transient".into(), OwnedVariant::from(true));
    }
    if has("persistent") {
        hints.insert("resident".into(), OwnedVariant::from(true));
    }
    Shape {
        icon: n.get("icon").map(|v| icon(v)).unwrap_or_default(),
        summary: clip(get_str(n, "title").unwrap_or_default()),
        body: clip(&body),
        actions,
        hints,
        runs,
        as_new: has("show-as-new"),
    }
}

/// The object path an app's `org.freedesktop.Application` is at: `org.example.App` is
/// `/org/example/App`, with `-` written `_`.
pub fn app_path(app_id: &str) -> String {
    format!("/{}", app_id.replace('.', "/").replace('-', "_"))
}

/// Whether `app_id` can be a well-known bus name the app owns.
pub fn bus_name_ok(app_id: &str) -> bool {
    zbus::names::WellKnownName::try_from(app_id).is_ok()
}
