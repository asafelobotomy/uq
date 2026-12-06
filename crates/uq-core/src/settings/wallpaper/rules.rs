//! Wallpaper rules: "show this picture or folder when ..." for a time of day, dates, weekdays or
//! a state of the desktop, and the events that move a slideshow on. The shell decides which rule
//! matches (`shell/logic/wallpaper-rules.js`); this only keeps the saved values well formed.

use super::super::{SettingError, check_known, invalid};
use super::check_path;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MAX_RULES: usize = 32;
const MAX_NAME_CHARS: usize = 64;

/// A state of the desktop a rule can follow.
pub const STATES: [&str; 5] = ["dark", "light", "battery", "plugged", "dnd"];
/// What moves a slideshow on besides its timer.
pub const EVENTS: [&str; 3] = ["login", "wake", "lock"];

/// One rule. Every condition it has must hold (none set is refused); the first rule that matches
/// wins over the entry's own picture or folder.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperRule {
    /// A label people chose, e.g. "Evenings".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// From this local time ("HH:MM") up to `time_to`; the window may wrap midnight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
    /// From this day of the year ("MM-DD") through `date_to`, both included; may wrap the new year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Days of the week, 1 Monday to 7 Sunday.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<u8>,
    /// One of [`STATES`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
}

impl WallpaperRule {
    pub const FIELDS: [&str; 9] = [
        "name",
        "time_from",
        "time_to",
        "date_from",
        "date_to",
        "days",
        "state",
        "image",
        "folder",
    ];
}

/// "HH:MM", 00:00 to 23:59.
pub fn valid_time(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && s[..2]
            .parse::<u8>()
            .is_ok_and(|h| h < 24 && b[0].is_ascii_digit())
        && s[3..]
            .parse::<u8>()
            .is_ok_and(|m| m < 60 && b[3].is_ascii_digit())
}

/// "MM-DD", a day that exists in a leap year.
pub fn valid_day(s: &str) -> bool {
    const LAST: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let b = s.as_bytes();
    if b.len() != 5
        || b[2] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit())
    {
        return false;
    }
    let (Ok(m), Ok(d)) = (s[..2].parse::<u8>(), s[3..].parse::<u8>()) else {
        return false;
    };
    (1..=12).contains(&m) && d >= 1 && d <= LAST[usize::from(m - 1)]
}

fn pair(
    key: &str,
    what: &str,
    a: &Option<String>,
    b: &Option<String>,
    ok: fn(&str) -> bool,
    shape: &str,
) -> Result<bool, SettingError> {
    match (a, b) {
        (None, None) => Ok(false),
        (Some(a), Some(b)) => {
            for v in [a, b] {
                if !ok(v) {
                    return Err(invalid(key, format!("{what} {v:?}: expected {shape}")));
                }
            }
            if what == "time" && a == b {
                return Err(invalid(key, "the start and end times must differ"));
            }
            Ok(true)
        }
        _ => Err(invalid(
            key,
            format!("a {what} range needs both a start and an end"),
        )),
    }
}

impl WallpaperRule {
    pub fn validate(&self, key: &str) -> Result<(), SettingError> {
        if let Some(n) = &self.name
            && (n.chars().count() > MAX_NAME_CHARS || n.chars().any(char::is_control))
        {
            return Err(invalid(
                key,
                format!("the name must be at most {MAX_NAME_CHARS} characters, on one line"),
            ));
        }
        let time = pair(
            key,
            "time",
            &self.time_from,
            &self.time_to,
            valid_time,
            "HH:MM",
        )?;
        let date = pair(
            key,
            "date",
            &self.date_from,
            &self.date_to,
            valid_day,
            "MM-DD",
        )?;
        let mut seen = [false; 8];
        for &d in &self.days {
            if !(1..=7).contains(&d) || std::mem::replace(&mut seen[usize::from(d)], true) {
                return Err(invalid(
                    key,
                    "days must be 1 (Monday) to 7 (Sunday), each once",
                ));
            }
        }
        if let Some(s) = &self.state
            && !STATES.contains(&s.as_str())
        {
            return Err(invalid(
                key,
                "state must be dark, light, battery, plugged or dnd",
            ));
        }
        if !time && !date && self.days.is_empty() && self.state.is_none() {
            return Err(invalid(key, "a rule needs at least one condition"));
        }
        match (&self.image, &self.folder) {
            (None, None) => return Err(invalid(key, "a rule needs a picture or a folder")),
            (Some(_), Some(_)) => {
                return Err(invalid(key, "a rule has a picture or a folder, not both"));
            }
            _ => {}
        }
        check_path(&format!("{key}.image"), &self.image)?;
        check_path(&format!("{key}.folder"), &self.folder)
    }
}

/// The API's strictness for one entry's `rules` and `change_on`.
pub fn check_keys(entry_key: &str, e: &serde_json::Value) -> Result<(), SettingError> {
    if let Some(rules) = e.get("rules").filter(|r| !r.is_null()) {
        let Some(list) = rules.as_array() else {
            return Err(invalid(&format!("{entry_key}.rules"), "expected a list"));
        };
        for (i, r) in list.iter().enumerate() {
            check_known(&format!("{entry_key}.rules.{i}"), r, &WallpaperRule::FIELDS)?;
        }
    }
    if let Some(on) = e.get("change_on").filter(|r| !r.is_null()) {
        let ok = on.as_array().is_some_and(|l| {
            l.iter().enumerate().all(|(i, v)| {
                v.as_str().is_some_and(|s| EVENTS.contains(&s)) && !l[..i].contains(v)
            })
        });
        if !ok {
            return Err(invalid(
                &format!("{entry_key}.change_on"),
                "expected a list of login, wake and lock, each at most once",
            ));
        }
    }
    Ok(())
}

/// Checks an entry's rules and events once loaded.
pub fn validate(
    key: &str,
    rules: &[WallpaperRule],
    change_on: &[String],
) -> Result<(), SettingError> {
    if rules.len() > MAX_RULES {
        return Err(invalid(
            &format!("{key}.rules"),
            format!("at most {MAX_RULES} rules"),
        ));
    }
    for (i, r) in rules.iter().enumerate() {
        r.validate(&format!("{key}.rules.{i}"))?;
    }
    let mut seen = Vec::new();
    for ev in change_on {
        if !EVENTS.contains(&ev.as_str()) || seen.contains(&ev) {
            return Err(invalid(
                &format!("{key}.change_on"),
                "expected login, wake and lock, each at most once",
            ));
        }
        seen.push(ev);
    }
    Ok(())
}

/// Rules as loaded from a file: a rule a newer uQ wrote that this one can't read is dropped
/// rather than failing the whole section.
pub fn lenient_rules<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<WallpaperRule>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    let list = match v {
        serde_json::Value::Array(list) => list,
        _ => Vec::new(),
    };
    Ok(list
        .into_iter()
        .filter_map(|r| serde_json::from_value(r).ok())
        .collect())
}

/// Events as loaded from a file: unknown or repeated ones are dropped.
pub fn lenient_events<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    let mut out: Vec<String> = Vec::new();
    for e in v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e.as_str())
    {
        if EVENTS.contains(&e) && !out.iter().any(|o| o == e) {
            out.push(e.to_owned());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
