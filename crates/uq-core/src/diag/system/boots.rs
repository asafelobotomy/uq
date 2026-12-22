//! Times the computer stopped without shutting down: it froze, lost power, or was held off, or
//! went to sleep and never woke up. A start whose journal has no shutdown in it ended that way.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use regex::Regex;
use serde::Deserialize;
use serde_json::Value;

use super::super::journal::{Entry, FIELDS, Query, field, journalctl};
use super::super::report::iso;
use super::super::{Registry, Severity};
use super::COMPUTER;

/// logind's "System is powering down / rebooting" and "will power off now", or systemd (as
/// process 1, not a user's) reaching its shutdown target.
const SHUT_DOWN: &[&str] = &[
    "MESSAGE_ID=98268866d1d54a499c4e98921d93bc40",
    "+",
    "MESSAGE_ID=9e7066279dc8403da79ce4b1a69064b2",
    "+",
    "_PID=1",
    "MESSAGE_ID=39f53479d3a045ac8e11786248231fbf",
    "UNIT=shutdown.target",
];

/// One start of the computer, as `journalctl --list-boots -o json` has it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Boot {
    /// 0 for the newest, -1 for the one before it. Not the same order as the times: after a
    /// power cut the clock can be days behind until the network sets it.
    #[serde(default)]
    pub index: i64,
    pub boot_id: String,
    pub first_entry: i64,
    pub last_entry: i64,
}

/// How a start ended when it wasn't a shutdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It just stopped.
    Sudden,
    /// The last thing it did was go to sleep.
    Asleep,
}

/// What the kernel's last lines (newest first) say about how a start ended; `None` when there
/// are none, because this user can't read them.
pub fn end_of(kernel: &str) -> Option<End> {
    static SLEEP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"PM: (?:suspend|hibernation: hibernation) (entry|exit)").unwrap()
    });
    let lines: Vec<String> = kernel
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| field(&v, "MESSAGE"))
        .collect();
    if lines.is_empty() {
        return None;
    }
    let slept = lines
        .iter()
        .find_map(|m| SLEEP.captures(m).map(|c| &c[1] == "entry"));
    Some(if slept == Some(true) {
        End::Asleep
    } else {
        End::Sudden
    })
}

/// The starts that ended without a shutdown and are worth a look: not this one, last heard of
/// between `from` and `to` (microseconds).
pub fn suspects(
    boots: Vec<Boot>,
    shut: &HashSet<String>,
    now: &str,
    from: i64,
    to: i64,
) -> Vec<Boot> {
    boots
        .into_iter()
        .filter(|b| b.boot_id != now && !shut.contains(&b.boot_id))
        .filter(|b| (from..=to).contains(&b.last_entry))
        .collect()
}

/// `b`'s end as a problem.
pub fn entry(b: &Boot, end: End, reg: &Registry) -> Entry {
    let at = iso(b.last_entry / 1_000_000);
    let (code, message) = match end {
        End::Sudden => (
            "SYS-001",
            format!("the last thing logged was at {at}, with no shutdown after it"),
        ),
        End::Asleep => (
            "SYS-002",
            format!("it went to sleep at {at} and was next started from off"),
        ),
    };
    Entry {
        time_us: b.last_entry,
        first_us: b.last_entry,
        source: COMPUTER.into(),
        severity: reg.get(code).map_or(Severity::Error, |c| c.severity),
        code: Some(code.into()),
        message,
        count: 1,
    }
}

fn this_boot() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .unwrap_or_default()
        .trim()
        .replace('-', "")
}

/// How the start `id` ended. A start that is over never changes, so it is read once.
fn how_ended(id: &str) -> Option<End> {
    static KNOWN: LazyLock<Mutex<HashMap<String, Option<End>>>> = LazyLock::new(Mutex::default);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    *known.entry(id.to_string()).or_insert_with(|| {
        let a = [
            "--no-pager",
            "-q",
            "-r",
            "-o",
            "json",
            FIELDS,
            "-n",
            "400",
            "-b",
            id,
            "_TRANSPORT=kernel",
        ];
        end_of(&journalctl(&a.map(String::from)))
    })
}

fn all() -> Vec<Boot> {
    let a = ["--no-pager", "-q", "--list-boots", "-o", "json"].map(String::from);
    let mut boots: Vec<Boot> = serde_json::from_str(&journalctl(&a)).unwrap_or_default();
    boots.sort_by_key(|b| b.index);
    boots
}

fn ended(boots: Vec<Boot>, from: i64, to: i64) -> Vec<(Boot, End)> {
    let now = this_boot();
    // Most looks end here: every start in the time asked for is this one.
    if suspects(boots.clone(), &HashSet::new(), &now, from, to).is_empty() {
        return Vec::new();
    }
    let mut a: Vec<String> = ["--no-pager", "-q", "-o", "json", FIELDS]
        .map(String::from)
        .to_vec();
    a.extend(SHUT_DOWN.iter().map(|s| s.to_string()));
    let shut: HashSet<String> = journalctl(&a)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| field(&v, "_BOOT_ID"))
        .collect();
    suspects(boots, &shut, &now, from, to)
        .into_iter()
        .filter_map(|b| how_ended(&b.boot_id).map(|e| (b, e)))
        .collect()
}

/// How the start before this one ended, when it wasn't a shutdown.
pub fn previous() -> Option<(Boot, End)> {
    let now = this_boot();
    let mut boots = all();
    let at = boots.iter().position(|b| b.boot_id == now)?;
    let before = boots.swap_remove(at.checked_sub(1)?);
    ended(vec![before], 0, i64::MAX).pop()
}

pub(super) fn read(q: &Query, reg: &Registry) -> Vec<Entry> {
    let Some(since) = &q.since else {
        return previous()
            .map(|(b, e)| entry(&b, e, reg))
            .into_iter()
            .collect();
    };
    let now = crate::clock::now_secs();
    let Some(from) = when(since, now) else {
        return Vec::new();
    };
    let to = q
        .until
        .as_deref()
        .and_then(|u| when(u, now))
        .unwrap_or(i64::MAX / 1_000_000);
    ended(all(), from * 1_000_000, to * 1_000_000)
        .iter()
        .map(|(b, e)| entry(b, *e, reg))
        .collect()
}

/// A `journalctl` time as seconds since the epoch: `-24h`, `-30min`, `-7d`, or a date and time
/// as journalctl takes it (`date` reads those). `None` for what neither knows.
pub fn when(s: &str, now: i64) -> Option<i64> {
    if let Some(r) = s.strip_prefix('-') {
        let (n, unit) = r.split_at(r.find(|c: char| !c.is_ascii_digit())?);
        let n: i64 = n.parse().ok()?;
        let secs = match unit {
            "s" => 1,
            "m" | "min" => 60,
            "h" => 3600,
            "d" => 86400,
            _ => return None,
        };
        return Some(now - n * secs);
    }
    // `date` reads "today" as now, journalctl as last midnight.
    let s = if s == "today" { "today 00:00" } else { s };
    super::super::report::run("date", &["-d", s, "+%s"])?
        .trim()
        .parse()
        .ok()
}
