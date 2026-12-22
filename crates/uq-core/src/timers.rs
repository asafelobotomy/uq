//! Timers and alarms: `timer 10 min tea`, `alarm 7:30 on weekdays`. Pure: what was typed, what
//! rings when, and the file they are kept in (`~/.local/state/uq/timers.json`). uqd's
//! `timers.rs` waits for them, the shell rings, and they are set from the clock's popup,
//! look=see>do_ and `uqctl timer`.
//!
//! Every time is a Unix second, so a timer keeps to the wall clock through a restart or suspend.

use jiff::civil::Weekday;
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use std::path::Path;

mod said;
pub use said::parse;

pub const FILE: &str = "timers.json";
pub const MAX: usize = 50;
pub const MAX_NAME: usize = 60;
/// The longest timer: a day. Anything later is an alarm.
pub const MAX_SECONDS: i64 = 24 * 3600;
/// "5 more minutes".
pub const SNOOZE: i64 = 5 * 60;
/// One that was due while the computer was off or asleep still rings when it is this late.
pub const LATE: i64 = 3600;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub name: String,
    /// When it rings next.
    pub at: i64,
    /// A timer's length; 0 for an alarm.
    pub seconds: i64,
    /// A paused timer's seconds left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<i64>,
    /// An alarm's local time, "07:30".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// An alarm's weekdays, 1 Monday to 7 Sunday; empty rings once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<u8>,
    /// An alarm that is kept but doesn't ring.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// Ringing now.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ringing: bool,
}

/// What to set, as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    Timer {
        seconds: i64,
        name: String,
    },
    Alarm {
        /// Minutes after midnight.
        minute: u16,
        days: Vec<u8>,
        name: String,
    },
}

/// "10 minutes", "1 hour 30 minutes", "45 seconds".
pub fn length_text(seconds: i64) -> String {
    let part = |n: i64, one: &str| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {one}s")),
    };
    let parts = [
        part(seconds / 3600, "hour"),
        part(seconds / 60 % 60, "minute"),
        part(seconds % 60, "second"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

pub fn time_text(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

fn minute_of(time: &str) -> Option<u16> {
    let (h, m) = time.split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// The next moment after `now` that the clock reads `minute`, on one of `days` (any, if empty).
/// A time the clocks skip in spring rings when they have moved on.
pub fn next_alarm(minute: u16, days: &[u8], now: &ZonedDateTime) -> Option<Timestamp> {
    let time = jiff::civil::time((minute / 60) as i8, (minute % 60) as i8, 0, 0);
    let mut date = now.date();
    for _ in 0..=7 {
        let day = Weekday::to_monday_one_offset(date.weekday()).unsigned_abs();
        if (days.is_empty() || days.contains(&day))
            && let Ok(at) = date
                .to_datetime(time)
                .to_zoned_datetime(now.time_zone().clone())
            && at.timestamp() > now.timestamp()
        {
            return Some(at.timestamp());
        }
        date = date.tomorrow().ok()?;
    }
    None
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Timers {
    pub all: Vec<Entry>,
}

impl Timers {
    /// A file that isn't there or can't be read is none.
    pub fn load(file: &Path) -> Timers {
        let Ok(text) = std::fs::read_to_string(file) else {
            return Timers::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            tracing::warn!("[STATE-002] timers and alarms: {e}; starting without any");
            Timers::default()
        })
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string(self).expect("timers serialise");
        crate::atomic::atomic_write(file, &text)
    }

    fn new_id(&self) -> String {
        (1..)
            .map(|n| n.to_string())
            .find(|id| self.all.iter().all(|e| e.id != *id))
            .expect("there is always a next number")
    }

    /// Set what was asked for. Err: a sentence.
    pub fn add(&mut self, ask: Ask, now: &ZonedDateTime) -> Result<&Entry, String> {
        if self.all.len() >= MAX {
            return Err(format!("There are {MAX} timers and alarms already."));
        }
        let id = self.new_id();
        let entry = match ask {
            Ask::Timer { seconds, name } => {
                if !(1..=MAX_SECONDS).contains(&seconds) {
                    return Err("A timer runs for at most a day.".into());
                }
                Entry {
                    id,
                    name,
                    at: now.timestamp().as_second() + seconds,
                    seconds,
                    ..Entry::default()
                }
            }
            Ask::Alarm { minute, days, name } => Entry {
                id,
                name,
                at: next_alarm(minute, &days, now)
                    .ok_or("That time doesn't come.")?
                    .as_second(),
                time: Some(time_text(minute)),
                days,
                ..Entry::default()
            },
        };
        self.all.push(entry);
        Ok(self.all.last().expect("just pushed"))
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.all.len();
        self.all.retain(|e| e.id != id);
        self.all.len() != before
    }

    /// Pause a running timer, or let a paused one go on. An alarm is turned off or on.
    pub fn toggle(&mut self, id: &str, now: &ZonedDateTime) -> bool {
        let secs = now.timestamp().as_second();
        let Some(e) = self.all.iter_mut().find(|e| e.id == id && !e.ringing) else {
            return false;
        };
        if let Some(time) = &e.time {
            e.off = !e.off;
            if let Some(at) = minute_of(time).and_then(|m| next_alarm(m, &e.days, now)) {
                e.at = at.as_second();
            }
        } else if let Some(left) = e.paused.take() {
            e.at = secs + left;
        } else {
            e.paused = Some((e.at - secs).max(1));
        }
        true
    }

    /// Stop one that rings: a timer and a one-time alarm are done, a repeating one waits for its
    /// next day. `snooze`: ring again in [`SNOOZE`] instead.
    pub fn stop(&mut self, id: &str, snooze: bool, now: &ZonedDateTime) -> bool {
        let Some(i) = self.all.iter().position(|e| e.id == id && e.ringing) else {
            return false;
        };
        let e = &mut self.all[i];
        e.ringing = false;
        if snooze {
            e.at = now.timestamp().as_second() + SNOOZE;
            return true;
        }
        let next = e.time.as_deref().and_then(minute_of);
        match next.and_then(|m| next_alarm(m, &e.days, now)) {
            Some(at) if !e.days.is_empty() => e.at = at.as_second(),
            // Kept, off, so the same alarm can be turned on again tomorrow.
            Some(_) => e.off = true,
            None => {
                self.all.remove(i);
            }
        }
        true
    }

    fn waits(e: &Entry) -> bool {
        !e.off && !e.ringing && e.paused.is_none()
    }

    /// When the next one rings.
    pub fn next(&self) -> Option<i64> {
        self.all
            .iter()
            .filter(|e| Self::waits(e))
            .map(|e| e.at)
            .min()
    }

    /// Start everything that is due ringing. One that is more than [`LATE`] late (the computer
    /// was off) doesn't ring: its name is in the second list. True when anything changed.
    pub fn due(&mut self, now: &ZonedDateTime) -> (Vec<Entry>, Vec<Entry>) {
        let secs = now.timestamp().as_second();
        let (mut rings, mut missed) = (Vec::new(), Vec::new());
        for e in self
            .all
            .iter_mut()
            .filter(|e| Self::waits(e) && e.at <= secs)
        {
            e.ringing = true;
            if secs - e.at > LATE {
                missed.push(e.clone());
            } else {
                rings.push(e.clone());
            }
        }
        for e in &missed {
            self.stop(&e.id, false, now);
        }
        (rings, missed)
    }
}

#[cfg(test)]
#[path = "timers_tests.rs"]
mod tests;
