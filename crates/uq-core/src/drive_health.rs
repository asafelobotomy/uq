//! How healthy each drive is, from what the drive itself reports (SMART), read through UDisks2 on
//! the system bus: no root, no smartmontools. [`udisks::read`] fetches, [`grade`] judges, and
//! [`Record`] remembers what uqd already announced. Used by uqd (the warning), Settings ›
//! Problems and `uqctl drives`.
//!
//! A drive's own "passed" is not enough: drives with hundreds of unreadable sectors still pass, so
//! bad sectors, data errors, a failed self-test and wear are judged too.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[cfg(any(test, feature = "test-bus"))]
pub mod fake;
pub mod udisks;

/// This many bad sectors on a hard disk means it is on its way out, whatever its own verdict.
pub const MANY_BAD_SECTORS: u64 = 100;
/// The rated life of an SSD, in percent used, from which it is worth watching.
const WORN_PERCENT: u8 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Hdd,
    Ssd,
    /// It doesn't say (a USB stick, a card).
    Other,
}

/// What a drive reports about itself. `None` is "not known".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Smart {
    /// The drive's own verdict: about to fail.
    pub failing: bool,
    /// Readings past the maker's limit right now.
    pub attrs_failing: u32,
    pub bad_sectors: Option<u64>,
    /// Reads that gave back wrong or no data (NVMe).
    pub media_errors: Option<u64>,
    pub percent_used: Option<u8>,
    /// NVMe critical warnings: "spare", "degraded", "readonly", "temperature", …
    pub critical: Vec<String>,
    pub selftest: String,
    pub temp_c: Option<i32>,
    pub hours: Option<u64>,
    /// Unix time of the reading.
    pub updated: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// Stable across restarts and ports.
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    /// Where it is mounted, shortest path first.
    pub holds: Vec<String>,
    pub smart: Result<Smart, NoSmart>,
}

/// Why a drive's health isn't known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSmart {
    Unsupported,
    Off,
    NotYet,
}

impl NoSmart {
    pub fn text(self) -> &'static str {
        match self {
            NoSmart::Unsupported => "This drive doesn't report its health.",
            NoSmart::Off => "Health reporting is switched off on this drive.",
            NoSmart::NotYet => "This drive hasn't reported its health yet.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Unknown,
    Good,
    Watch,
    Failing,
}

/// One thing wrong with a drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// Stable: what [`Record`] remembers.
    pub key: &'static str,
    pub level: Level,
    pub text: String,
    /// How many, for findings that can grow (bad sectors, data errors); else 0.
    pub count: u64,
}

fn found(key: &'static str, level: Level, text: impl Into<String>, count: u64) -> Finding {
    Finding {
        key,
        level,
        text: text.into(),
        count,
    }
}

/// Self-test results that mean the drive found a fault; the rest passed, stopped or still run.
fn selftest_failed(s: &str) -> bool {
    s.starts_with("error_")
        || matches!(
            s,
            "fatal" | "fatal_error" | "known_seg_fail" | "unknown_seg_fail"
        )
}

/// "1 bad sector", "1640 bad sectors".
fn count_of(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Everything wrong with a drive, worst first.
pub fn findings(kind: Kind, s: &Smart) -> Vec<Finding> {
    use Level::{Failing, Watch};
    let mut out = Vec::new();
    if s.failing {
        out.push(found(
            "failing",
            Failing,
            "The drive itself says it is failing.",
            0,
        ));
    }
    for w in &s.critical {
        out.push(match w.as_str() {
            "spare" => found(
                "spare",
                Failing,
                "It has almost no spare space left to replace worn-out parts.",
                0,
            ),
            "degraded" => found(
                "degraded",
                Failing,
                "It has had so many errors that it is no longer reliable.",
                0,
            ),
            "readonly" => found(
                "readonly",
                Failing,
                "It has locked itself: files can be read but not saved.",
                0,
            ),
            "temperature" => found("hot", Watch, "It is outside its safe temperature.", 0),
            _ => found("warning", Watch, "It reports a hardware problem.", 0),
        });
    }
    if let Some(n) = s.bad_sectors.filter(|n| *n > 0) {
        // An SSD swaps out worn blocks as it ages; a hard disk that does is losing its surface.
        let level = if kind != Kind::Ssd && n >= MANY_BAD_SECTORS {
            Failing
        } else {
            Watch
        };
        let n_text = count_of(n, "bad sector, a spot", "bad sectors, spots");
        out.push(found(
            "bad-sectors",
            level,
            format!("It has {n_text} that can no longer hold data."),
            n,
        ));
    }
    if let Some(n) = s.media_errors.filter(|n| *n > 0) {
        let times = count_of(n, "time", "times");
        out.push(found(
            "data-errors",
            Watch,
            format!("It failed to give back saved data {times}."),
            n,
        ));
    }
    if selftest_failed(&s.selftest) {
        out.push(found(
            "self-test",
            Watch,
            "Its last self-test found a fault.",
            0,
        ));
    }
    if s.attrs_failing > 0 && !s.failing {
        out.push(found(
            "limits",
            Watch,
            "One of its health readings is past the maker's limit.",
            0,
        ));
    }
    if let Some(p) = s.percent_used.filter(|p| *p >= WORN_PERCENT) {
        out.push(found(
            "worn",
            Watch,
            format!("It has used {p}% of the life its maker planned for."),
            0,
        ));
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.level));
    out
}

/// A drive with its verdict, as Settings and `uqctl drives --json` show it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub holds: Vec<String>,
    pub level: Level,
    pub findings: Vec<Finding>,
    /// What to do, or why nothing is known; "" for a healthy drive.
    pub advice: String,
    pub temp_c: Option<i32>,
    pub hours: Option<u64>,
    pub bad_sectors: Option<u64>,
    pub percent_used: Option<u8>,
    pub updated: Option<u64>,
}

pub fn grade(d: Drive) -> Report {
    let (list, smart, unknown) = match d.smart {
        Ok(s) => (findings(d.kind, &s), s, None),
        Err(why) => (Vec::new(), Smart::default(), Some(why)),
    };
    let level = match unknown {
        Some(_) => Level::Unknown,
        None => list.first().map_or(Level::Good, |f| f.level),
    };
    let advice = match level {
        Level::Failing => {
            "Copy everything you want to keep to another drive now, then replace this one."
        }
        Level::Watch if list.iter().all(|f| f.key == "hot") => {
            "Check that air can get to it and the fans are running."
        }
        Level::Watch => "It may keep working for years, but make sure its files are backed up.",
        Level::Good => "",
        Level::Unknown => unknown.map_or("", NoSmart::text),
    };
    Report {
        id: d.id,
        name: d.name,
        kind: d.kind,
        size: d.size,
        holds: d.holds,
        level,
        findings: list,
        advice: advice.to_string(),
        temp_c: smart.temp_c,
        hours: smart.hours,
        bad_sectors: smart.bad_sectors,
        percent_used: smart.percent_used,
        updated: unknown.is_none().then_some(smart.updated),
    }
}

/// What uqd announced, by drive id and finding key, with the count it had then:
/// `~/.local/state/uq/drive-health.json`. A drive that is unplugged keeps its entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub announced: BTreeMap<String, BTreeMap<String, u64>>,
}

impl Record {
    pub fn path(state_dir: &Path) -> PathBuf {
        state_dir.join("drive-health.json")
    }

    /// The saved record; an empty one when there is none or it can't be read.
    pub fn load(state_dir: &Path) -> Record {
        std::fs::read_to_string(Self::path(state_dir))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, state_dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(state_dir)?;
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::atomic::atomic_write(&Self::path(state_dir), &text)
    }

    /// The findings of `r` not announced yet, or grown since; they count as announced from now.
    /// A finding that went away (a drive that cooled down) is forgotten, so it can come back; a
    /// drive whose health isn't known now keeps what was said.
    pub fn take_new(&mut self, r: &Report) -> Vec<Finding> {
        if r.level == Level::Unknown {
            return Vec::new();
        }
        let old = self.announced.remove(&r.id).unwrap_or_default();
        if !r.findings.is_empty() {
            let now = r.findings.iter().map(|f| (f.key.to_string(), f.count));
            self.announced.insert(r.id.clone(), now.collect());
        }
        r.findings
            .iter()
            .filter(|f| old.get(f.key).is_none_or(|n| f.count > *n))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests;
