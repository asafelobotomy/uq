//! Profiles that switch themselves: the Automatic tab's half of the page, over uqd's
//! `auto_profiles` section (uq_core::profile::auto; uqd's `auto_profiles.rs` follows the rules).

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use uq_core::client::DesktopProxy;
use uq_core::paths::Paths;
use uq_core::profile::auto::{
    ANY_SCREEN, AutoProfiles, AutoRule, DND, DOMAIN, MEMO_FILE, Memo, PowerSource, other_screens,
};
use zbus::Result;

use super::failure;
use crate::pages::runner::{ORIGIN, parse_json};

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Where the rest of the tab's state comes from.
pub struct Sources {
    /// What uqd noted about the rule in force.
    pub memo: PathBuf,
    /// noti-fi's command, for its focus modes.
    pub notify: String,
    /// The computer's power supplies, to tell a laptop from a desktop.
    pub power: PathBuf,
}

impl Sources {
    pub fn system() -> Self {
        Self {
            memo: Paths::from_env().state_file.with_file_name(MEMO_FILE),
            notify: "notify".into(),
            power: "/sys/class/power_supply".into(),
        }
    }
}

/// A change to the rules.
#[derive(Debug, Clone)]
pub enum Edit {
    /// Add a rule (its id is empty), or replace the one with its id.
    Save(Box<AutoRule>),
    Remove(String),
    /// Off without being deleted.
    Off(String, bool),
    /// One place earlier: the first rule that applies wins.
    Up(String),
}

/// The first id of the form `rule-N` that isn't taken.
fn new_id(rules: &[AutoRule]) -> String {
    (1..)
        .map(|n| format!("rule-{n}"))
        .find(|id| rules.iter().all(|r| r.id != *id))
        .expect("there is always a next number")
}

fn edit(rules: &mut Vec<AutoRule>, edit: Edit) {
    let at = |rules: &[AutoRule], id: &str| rules.iter().position(|r| r.id == id);
    match edit {
        Edit::Save(mut rule) => match at(rules, &rule.id) {
            Some(i) => rules[i] = *rule,
            None => {
                rule.id = new_id(rules);
                rules.push(*rule);
            }
        },
        Edit::Remove(id) => rules.retain(|r| r.id != id),
        Edit::Off(id, off) => {
            if let Some(i) = at(rules, &id) {
                rules[i].off = off;
            }
        }
        Edit::Up(id) => {
            if let Some(i) = at(rules, &id).filter(|i| *i > 0) {
                rules.swap(i, i - 1);
            }
        }
    }
}

async fn stored(proxy: &DesktopProxy<'_>) -> Result<AutoProfiles> {
    let section = parse_json(&proxy.get_section(DOMAIN).await?)?;
    AutoProfiles::from_section(&section).map_err(|e| failure(e.to_string()))
}

pub async fn change(proxy: &DesktopProxy<'_>, change: Edit) -> Result<()> {
    let mut auto = stored(proxy).await?;
    edit(&mut auto.rules, change);
    proxy
        .set_section(DOMAIN, &auto.section().to_string(), ORIGIN)
        .await
}

/// "Monday to Friday", "Saturday and Sunday", "Monday, Wednesday and Friday".
fn days(days: &[u8]) -> String {
    let mut all: Vec<u8> = days.to_vec();
    all.sort_unstable();
    let name = |d: &u8| DAYS[usize::from(d - 1)];
    match all.as_slice() {
        [first, .., last] if all.len() > 2 && usize::from(last - first) == all.len() - 1 => {
            format!("{} to {}", name(first), name(last))
        }
        [rest @ .., last] if !rest.is_empty() => {
            let rest: Vec<&str> = rest.iter().map(name).collect();
            format!("{} and {}", rest.join(", "), name(last))
        }
        one => one.first().map(name).unwrap_or_default().to_string(),
    }
}

/// When the rule applies, as a sentence: "A game is open and it runs on the battery".
fn when(r: &AutoRule) -> String {
    let mut parts = Vec::new();
    if r.game {
        parts.push("a game is open".to_string());
    }
    match r.power {
        Some(PowerSource::Battery) => parts.push("it runs on the battery".into()),
        Some(PowerSource::Plugged) => parts.push("it is plugged in".into()),
        None => {}
    }
    if let Some(n) = r.battery_below {
        parts.push(format!("the battery is below {n}%"));
    }
    match r.screen.as_deref() {
        Some(ANY_SCREEN) => parts.push("another screen is connected".into()),
        Some(s) => parts.push(format!("{s} is connected")),
        None => {}
    }
    let time = r.time_from.as_ref().zip(r.time_to.as_ref());
    let time = time.map(|(from, to)| format!("{from} to {to}"));
    let on = (!r.days.is_empty()).then(|| days(&r.days));
    match (on, time) {
        (Some(d), Some(t)) => parts.push(format!("it is {d}, {t}")),
        (Some(one), None) | (None, Some(one)) => parts.push(format!("it is {one}")),
        (None, None) => {}
    }
    let text = parts.join(" and ");
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// What the rule does: "Gaming, Do not disturb".
fn does(r: &AutoRule, profiles: &[(String, String)], modes: &[(String, String)]) -> String {
    let name = |all: &[(String, String)], id: &str| {
        all.iter()
            .find(|(i, _)| i == id)
            .map_or_else(|| format!("{id} (not there any more)"), |(_, n)| n.clone())
    };
    let profile = r.profile.as_deref().map(|p| name(profiles, p));
    let hold = r.notifications.as_deref().map(|n| match n {
        DND => "Do not disturb".to_string(),
        // Without noti-fi there is no list to miss it in.
        mode if modes.is_empty() => format!("{mode} focus"),
        mode => format!("{} focus", name(modes, mode)),
    });
    [profile, hold]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// noti-fi's focus modes as `(name, label)`; None without noti-fi.
async fn focus_modes(notify: &str) -> Option<Vec<(String, String)>> {
    let run = tokio::process::Command::new(notify)
        .args(["focus", "list", "--json"])
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let out = tokio::time::timeout(Duration::from_secs(2), run)
        .await
        .ok()?
        .ok()?;
    let v: Value = serde_json::from_slice(&out.stdout).ok()?;
    let modes = v["modes"].as_object()?.iter().map(|(name, m)| {
        let label = m["label"].as_str().filter(|l| !l.is_empty());
        (name.clone(), label.unwrap_or(name).to_string())
    });
    Some(modes.collect())
}

fn has_battery(supplies: &Path) -> bool {
    std::fs::read_dir(supplies).is_ok_and(|dir| {
        dir.flatten().any(|e| {
            let read = |f: &str| std::fs::read_to_string(e.path().join(f)).unwrap_or_default();
            // A mouse's or headset's own battery says so in `scope`.
            read("type").trim() == "Battery" && read("scope").trim() != "Device"
        })
    })
}

/// `{rules: [{…the rule, when, does, on, waiting}], modes: [{id, name}] | null, screens: [name],
/// battery}`. `on`: in force now. `waiting`: overruled by hand until it ends once.
pub async fn snapshot(
    proxy: &DesktopProxy<'_>,
    from: &Sources,
    profiles: &[(String, String)],
) -> Result<Value> {
    let auto = stored(proxy).await?;
    let memo: Memo = std::fs::read_to_string(&from.memo)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let modes = focus_modes(&from.notify).await;
    let outputs = proxy.list_outputs().await.unwrap_or_default();
    let outputs: Value = serde_json::from_str(&outputs).unwrap_or_default();
    let mut screens = other_screens(&outputs["live"]);
    // One that is in a rule but not connected now can still be chosen.
    for s in auto.rules.iter().filter_map(|r| r.screen.as_ref()) {
        if s != ANY_SCREEN && !screens.contains(s) {
            screens.push(s.clone());
        }
    }
    let known = modes.clone().unwrap_or_default();
    let rules: Vec<Value> = auto
        .rules
        .iter()
        .map(|r| {
            let mut v = serde_json::to_value(r).expect("a rule serialises");
            v["when"] = when(r).into();
            v["does"] = does(r, profiles, &known).into();
            v["on"] = memo.on.as_ref().is_some_and(|on| on.rule == r.id).into();
            v["waiting"] = memo.skip.contains(&r.id).into();
            v
        })
        .collect();
    Ok(json!({
        "rules": rules,
        "modes": modes.map(|m| m
            .into_iter()
            .map(|(id, name)| json!({"id": id, "name": name}))
            .collect::<Vec<_>>()),
        "screens": screens,
        "battery": has_battery(&from.power),
    }))
}
