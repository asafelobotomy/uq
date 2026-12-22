//! Profiles that switch themselves (`auto_profiles`): "while a game is open, use Gaming", "on
//! battery, use Travel", "on weekdays from 09:00 to 17:00, use Work and hold notifications".
//!
//! This is the pure part: the saved rules, whether one holds now ([`AutoRule::holds`]) and what
//! to do about it ([`decide`]). uqd's `auto_profiles.rs` watches the machine and does it.
//!
//! The first rule in the list that holds wins. When it ends, what was on before comes back. A
//! change by hand wins over every rule that holds at that moment, until that rule has ended once.

use super::valid_id;
use crate::settings::wallpaper::rules::valid_time;
use crate::settings::{SettingError, check_known, invalid};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const DOMAIN: &str = "auto_profiles";
/// The file in uQ's state folder that holds the [`Memo`].
pub const MEMO_FILE: &str = "auto-profiles.json";
pub const MAX_RULES: usize = 32;
/// `screen` for any screen that isn't the laptop's own.
pub const ANY_SCREEN: &str = "any";
/// `notifications` for Do not disturb; anything else names one of noti-fi's focus modes.
pub const DND: &str = "dnd";
const MAX_SCREEN_CHARS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PowerSource {
    Battery,
    Plugged,
}

/// One rule. Every condition it has must hold; at least one is required.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AutoRule {
    pub id: String,
    /// Off without being deleted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// The profile to use; without one the rule only changes the notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// [`DND`] or a focus mode of noti-fi's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications: Option<String>,

    /// A game is open.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub game: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<PowerSource>,
    /// The battery is below this percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_below: Option<u8>,
    /// A screen is connected: [`ANY_SCREEN`], or its make, model and serial as Hyprland has them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// Days of the week, 1 Monday to 7 Sunday. Empty: every day.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<u8>,
    /// From this local time ("HH:MM") up to `time_to`; the window may wrap midnight, and then
    /// `days` are the days it starts on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
}

/// What the rules are looked at against.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Now {
    pub game: bool,
    /// On battery power. None: this machine has no battery.
    pub battery: Option<bool>,
    pub level: Option<u8>,
    /// Connected screens besides a laptop's own, by description.
    pub screens: Vec<String>,
    /// 1 Monday to 7 Sunday.
    pub day: u8,
    /// Minutes since local midnight.
    pub minute: u16,
}

/// Connected screens besides a laptop's own, from Hyprland's or uqd's list of outputs.
pub fn other_screens(outputs: &Value) -> Vec<String> {
    let own = |name: &str| ["eDP", "LVDS", "DSI"].iter().any(|p| name.starts_with(p));
    outputs
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| !o["name"].as_str().is_none_or(own))
        .filter_map(|o| o["description"].as_str())
        .map(str::to_string)
        .collect()
}

fn minutes(t: &str) -> Option<u16> {
    let (h, m) = t.split_once(':')?;
    Some(h.parse::<u16>().ok()? * 60 + m.parse::<u16>().ok()?)
}

impl AutoRule {
    fn has_condition(&self) -> bool {
        self.game
            || self.power.is_some()
            || self.battery_below.is_some()
            || self.screen.is_some()
            || !self.days.is_empty()
            || self.time_from.is_some()
    }

    /// Whether it depends on the clock.
    pub fn timed(&self) -> bool {
        !self.off && (!self.days.is_empty() || self.time_from.is_some())
    }

    fn time_holds(&self, now: &Now) -> bool {
        let on = |d: u8| self.days.is_empty() || self.days.contains(&d);
        let window = self
            .time_from
            .as_deref()
            .and_then(minutes)
            .zip(self.time_to.as_deref().and_then(minutes));
        match window {
            None => on(now.day),
            Some((from, to)) if from < to => on(now.day) && (from..to).contains(&now.minute),
            Some((from, to)) => {
                let yesterday = if now.day == 1 { 7 } else { now.day - 1 };
                (on(now.day) && now.minute >= from) || (on(yesterday) && now.minute < to)
            }
        }
    }

    pub fn holds(&self, now: &Now) -> bool {
        !self.off
            && self.has_condition()
            && (!self.game || now.game)
            && match self.power {
                None => true,
                Some(PowerSource::Battery) => now.battery == Some(true),
                // A desktop computer is always plugged in.
                Some(PowerSource::Plugged) => now.battery != Some(true),
            }
            && self
                .battery_below
                .is_none_or(|n| now.level.is_some_and(|l| l < n))
            && match self.screen.as_deref() {
                None => true,
                Some(ANY_SCREEN) => !now.screens.is_empty(),
                Some(s) => now.screens.iter().any(|d| d == s),
            }
            && self.time_holds(now)
    }

    fn check(&self) -> Result<(), String> {
        if !valid_id(&self.id) {
            return Err("its id can only use a–z, 0–9 and dashes".into());
        }
        if self.profile.is_none() && self.notifications.is_none() {
            return Err("choose a profile, or what notifications should do".into());
        }
        if self.profile.as_deref().is_some_and(|p| !valid_id(p)) {
            return Err("that isn't a profile".into());
        }
        if self
            .notifications
            .as_deref()
            .is_some_and(|n| !valid_mode(n))
        {
            return Err("that isn't a focus mode".into());
        }
        if !self.has_condition() {
            return Err("choose when it applies".into());
        }
        if self.battery_below.is_some_and(|n| !(1..=100).contains(&n)) {
            return Err("the battery level must be from 1 to 100".into());
        }
        if self.screen.as_deref().is_some_and(|s| {
            s.is_empty() || s.chars().count() > MAX_SCREEN_CHARS || s.chars().any(char::is_control)
        }) {
            return Err("that isn't a screen".into());
        }
        let days: BTreeSet<u8> = self.days.iter().copied().collect();
        if days.len() != self.days.len() || days.iter().any(|d| !(1..=7).contains(d)) {
            return Err("days are 1 (Monday) to 7 (Sunday), each once".into());
        }
        match (&self.time_from, &self.time_to) {
            (None, None) => Ok(()),
            (Some(a), Some(b)) if valid_time(a) && valid_time(b) && a != b => Ok(()),
            (Some(a), Some(b)) if a == b => Err("the start and end times must differ".into()),
            _ => Err("times are HH:MM, a start and an end".into()),
        }
    }
}

/// A name noti-fi may use for a focus mode, safe as a program argument.
fn valid_mode(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('-')
        && !s.chars().any(|c| c.is_control())
        && s != "off"
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct AutoProfiles {
    pub rules: Vec<AutoRule>,
}

/// Loads rule by rule: one that doesn't parse or isn't valid is dropped with a log line.
impl<'de> Deserialize<'de> for AutoProfiles {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        let mut out = AutoProfiles::default();
        for raw in v["rules"].as_array().into_iter().flatten().take(MAX_RULES) {
            let rule = serde_json::from_value::<AutoRule>(raw.clone())
                .map_err(|e| e.to_string())
                .and_then(|r| r.check().map(|()| r));
            match rule {
                Ok(r) if out.rules.iter().any(|o| o.id == r.id) => {
                    tracing::warn!(
                        "[STATE-002] state: automatic profile rule {:?} is there twice",
                        r.id
                    );
                }
                Ok(r) => out.rules.push(r),
                Err(e) => {
                    tracing::warn!("[STATE-002] state: dropping an automatic profile rule: {e}")
                }
            }
        }
        Ok(out)
    }
}

impl AutoProfiles {
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Whether a rule that is on needs `what` watched.
    fn any(&self, what: impl Fn(&AutoRule) -> bool) -> bool {
        self.rules.iter().any(|r| !r.off && what(r))
    }

    pub fn needs_windows(&self) -> bool {
        self.any(|r| r.game)
    }

    pub fn needs_battery(&self) -> bool {
        self.any(|r| r.power.is_some() || r.battery_below.is_some())
    }

    /// Minutes from `minute` (since midnight) until a rule may start or end by the clock: the
    /// next start or end time, or midnight for the weekday. None: no rule looks at the clock.
    pub fn next_change(&self, minute: u16) -> Option<u16> {
        const DAY: u16 = 24 * 60;
        self.rules
            .iter()
            .filter(|r| r.timed())
            .flat_map(|r| [r.time_from.as_deref(), r.time_to.as_deref(), Some("00:00")])
            .flatten()
            .filter_map(minutes)
            .map(|t| match (t + DAY - minute) % DAY {
                0 => DAY,
                n => n,
            })
            .min()
    }

    pub fn section(&self) -> Value {
        json!({ "rules": self.rules })
    }

    /// A whole-section write; anything not valid refuses it.
    pub fn from_section(v: &Value) -> Result<AutoProfiles, SettingError> {
        check_known(DOMAIN, v, &["rules"])?;
        let raw = v["rules"]
            .as_array()
            .ok_or_else(|| invalid(DOMAIN, "rules must be a list"))?;
        if raw.len() > MAX_RULES {
            return Err(invalid(DOMAIN, format!("at most {MAX_RULES} rules")));
        }
        let mut rules: Vec<AutoRule> = Vec::new();
        for (i, r) in raw.iter().enumerate() {
            let key = format!("{DOMAIN}.rules[{i}]");
            let r: AutoRule =
                serde_json::from_value(r.clone()).map_err(|e| invalid(&key, e.to_string()))?;
            r.check().map_err(|e| invalid(&key, e))?;
            if rules.iter().any(|o| o.id == r.id) {
                return Err(invalid(&key, "two rules have the same id"));
            }
            rules.push(r);
        }
        Ok(AutoProfiles { rules })
    }
}

/// What a rule changed, and what was there before. Kept on disk, so a restart in the middle of a
/// rule still puts things back when it ends.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memo {
    /// The rule in force.
    pub on: Option<InForce>,
    /// Rules a change by hand has overruled; each until it stops holding.
    pub skip: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InForce {
    pub rule: String,
    /// The profile it set, and the one that was on before ("" for none).
    pub profile: Option<(String, String)>,
    /// The same for the notifications: [`DND`], a focus mode, or "" for neither.
    pub notifications: Option<(String, String)>,
}

/// What to change now; None leaves that alone. "" turns the profile (or the hold) off.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Step {
    pub profile: Option<String>,
    pub notifications: Option<String>,
}

/// Compare the rules with what is on (`profile` and `notifications`, "" for none), update the
/// memo and say what to change.
pub fn decide(
    rules: &[AutoRule],
    now: &Now,
    profile: &str,
    notifications: &str,
    memo: &mut Memo,
) -> Step {
    let holding: Vec<&AutoRule> = rules.iter().filter(|r| r.holds(now)).collect();
    memo.skip.retain(|id| holding.iter().any(|r| r.id == *id));
    // Something the rule set is no longer as it set it: changed by hand, so hands off.
    let by_hand = memo.on.as_ref().is_some_and(|on| {
        let differs = |set: &Option<(String, String)>, is: &str| {
            set.as_ref().is_some_and(|(set, _)| set != is)
        };
        differs(&on.profile, profile) || differs(&on.notifications, notifications)
    });
    let mut step = Step::default();
    let mut before = (profile.to_string(), notifications.to_string());
    if let Some(on) = &memo.on {
        // What was chosen by hand stays; the other thing the rule had changed goes back.
        if by_hand {
            memo.skip.extend(holding.iter().map(|r| r.id.clone()));
        }
        let put_back = |set: &Option<(String, String)>, is: &str| {
            set.as_ref()
                .filter(|(set, _)| set == is)
                .map_or(is.to_string(), |(_, was)| was.clone())
        };
        before = (
            put_back(&on.profile, profile),
            put_back(&on.notifications, notifications),
        );
    }
    let want = holding.into_iter().find(|r| !memo.skip.contains(&r.id));
    if let (Some(w), Some(on)) = (want, &memo.on)
        && w.id == on.rule
        && on.profile.as_ref().map(|p| &p.0) == w.profile.as_ref()
        && on.notifications.as_ref().map(|n| &n.0) == w.notifications.as_ref()
    {
        return step;
    }
    let (to_profile, to_notifications) = match want {
        None => {
            memo.on = None;
            before
        }
        Some(w) => {
            let to = (
                w.profile.clone().unwrap_or_else(|| before.0.clone()),
                w.notifications.clone().unwrap_or_else(|| before.1.clone()),
            );
            memo.on = Some(InForce {
                rule: w.id.clone(),
                profile: w.profile.clone().map(|p| (p, before.0)),
                notifications: w.notifications.clone().map(|n| (n, before.1)),
            });
            to
        }
    };
    if to_profile != profile {
        step.profile = Some(to_profile);
    }
    if to_notifications != notifications {
        step.notifications = Some(to_notifications);
    }
    step
}

#[cfg(test)]
#[path = "auto_tests.rs"]
mod tests;
