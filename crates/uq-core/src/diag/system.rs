//! What the computer itself logged that a person would want to know about, put under uQ's codes:
//! apps closed because memory ran out, graphics, drive and hardware errors, freezes (the kernel,
//! earlyoom, systemd-oomd), services that kept stopping (systemd), apps that crashed (systemd-coredump, [`apps`]) and times the computer
//! stopped without shutting down or never woke from sleep ([`boots`]).
//!
//! The system's lines need a user who may read the system journal (on Arch, one in `wheel`);
//! without that there is just less to show.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::journal::{Entry, FIELDS, Query, base_args, field, journalctl, source_of};
use super::{Registry, Severity, area};

pub mod apps;
pub mod boots;

/// The source of a problem of the computer's own rather than an app's.
pub const COMPUTER: &str = "computer";

/// A kind of line the kernel writes.
struct Signature {
    code: &'static str,
    /// Matched by journalctl (PCRE) and again here, so only what both know.
    pattern: &'static str,
}

const SIGNATURES: &[Signature] = &[
    Signature {
        code: "SYS-004",
        pattern: r"NVRM: Xid|GPU HANG|ring \S+ timeout|GPU reset begin",
    },
    Signature {
        code: "SYS-005",
        pattern: r"I/O error, dev (sd|nvme|mmcblk|vd|dm-)|BTRFS (error|critical)|EXT4-fs error|XFS \(\S+\): .*[Cc]orruption",
    },
    Signature {
        code: "SYS-006",
        pattern: r"mce: \[Hardware Error\]|EDAC .*(CE|UE) .*error",
    },
    Signature {
        code: "SYS-007",
        pattern: r"temperature above threshold|critical temperature reached",
    },
    Signature {
        code: "SYS-008",
        pattern: r"soft lockup|hard LOCKUP|blocked for more than [0-9]+ seconds|detected stalls",
    },
    Signature {
        code: "SYS-009",
        pattern: r"snd_\S+ .*dma error",
    },
];

/// systemd's line about starting uQ's bar again. It is never given up on, so a bar that can't run
/// has to be noticed by how often this comes.
const BAR_RESTARTED: &str = r"^uq-shell\.service: Scheduled restart job";
/// systemd's line about a service that kept stopping and won't be started again.
const GAVE_UP: &str = r"^(\S+): Failed with result 'start-limit-hit'";

/// The lines that say a program was closed to free memory: the kernel's, earlyoom's and
/// systemd-oomd's.
const KILLED: &str =
    r"Killed process [0-9]+|sending SIG(TERM|KILL) to process [0-9]+|Killed /\S+ due to";

static COMPILED: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    SIGNATURES
        .iter()
        .map(|s| (s.code, Regex::new(s.pattern).unwrap()))
        .collect()
});

/// A program closed to free memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Killed {
    pub name: String,
    /// "" for systemd-oomd, which closes a whole app.
    pub pid: String,
    /// What it was using, when the line says.
    pub mb: Option<u64>,
}

/// Read a line of the kernel's, earlyoom's or systemd-oomd's.
pub fn killed(message: &str) -> Option<Killed> {
    static KERNEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"Killed process (\d+) \(([^)]*)\)(?:.*anon-rss:(\d+)kB)?").unwrap()
    });
    static EARLYOOM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"sending SIG(?:TERM|KILL) to process (\d+) uid \d+ "([^"]*)"(?:.*VmRSS (\d+) MiB)?"#,
        )
        .unwrap()
    });
    static OOMD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"Killed /\S*?/([^/\s]+) due to").unwrap());
    let num = |c: &regex::Captures| c.get(3).and_then(|m| m.as_str().parse::<u64>().ok());
    if let Some(c) = EARLYOOM.captures(message) {
        return Some(Killed {
            name: c[2].to_string(),
            pid: c[1].to_string(),
            mb: num(&c),
        });
    }
    if let Some(c) = KERNEL.captures(message) {
        return Some(Killed {
            name: c[2].to_string(),
            pid: c[1].to_string(),
            mb: num(&c).map(|kb| kb / 1024),
        });
    }
    OOMD.captures(message).map(|c| Killed {
        name: app_of_unit(&c[1]),
        pid: String::new(),
        mb: None,
    })
}

/// The unit a line says was given up on.
pub fn gave_up(message: &str) -> Option<&str> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(GAVE_UP).unwrap());
    RE.captures(message)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
}

/// Whether a line is systemd starting uQ's bar again after it stopped by itself.
pub fn bar_restarted(message: &str) -> bool {
    message.starts_with("uq-shell.service: Scheduled restart job")
}

/// `app-uq-firefox-1a2b.scope` → `firefox`; a name it can't read stays as it is.
fn app_of_unit(unit: &str) -> String {
    let u = unit.trim_end_matches(".scope").trim_end_matches(".service");
    let Some(u) = u.strip_prefix("app-") else {
        return u.to_string();
    };
    let u = u.strip_prefix("uq-").unwrap_or(u);
    u.split(['-', '@']).next().unwrap_or(u).to_string()
}

impl Killed {
    pub fn text(&self) -> String {
        match self.mb {
            Some(mb) => format!(
                "{} was closed because memory ran out (it was using {mb} MB)",
                self.name
            ),
            None => format!("{} was closed because memory ran out", self.name),
        }
    }
}

/// An entry under `code`, at the time of the journal line `v`.
fn entry(v: &Value, code: &str, source: &str, message: String, reg: &Registry) -> Entry {
    let time_us = field(v, "__REALTIME_TIMESTAMP")
        .and_then(|t| t.parse().ok())
        .unwrap_or(0);
    Entry {
        time_us,
        first_us: time_us,
        source: source.into(),
        severity: reg.get(code).map_or(Severity::Warn, |c| c.severity),
        code: Some(code.into()),
        message,
        count: 1,
    }
}

/// One line of the kernel's or a memory guard's as a problem. A program both asked and then made
/// to close (SIGTERM, SIGKILL) counts once: `closed` holds the ones already met.
pub fn parse_line(line: &str, reg: &Registry, closed: &mut HashSet<String>) -> Option<Entry> {
    let v: Value = serde_json::from_str(line).ok()?;
    let message = field(&v, "MESSAGE")?;
    if let Some(k) = killed(&message) {
        let boot = field(&v, "_BOOT_ID").unwrap_or_default();
        if !k.pid.is_empty() && !closed.insert(format!("{boot} {}", k.pid)) {
            return None;
        }
        return Some(entry(&v, "SYS-003", &k.name, k.text(), reg));
    }
    if let Some(unit) = gave_up(&message) {
        let text = format!("{unit} kept stopping, so it isn't being started any more");
        return Some(entry(&v, "SYS-010", &source_of(unit), text, reg));
    }
    let (code, _) = COMPILED.iter().find(|(_, re)| re.is_match(&message))?;
    Some(entry(&v, code, COMPUTER, message, reg))
}

/// The `journalctl` arguments for the kernel's and the memory guards' lines.
fn args(q: &Query, reg: &Registry) -> Vec<String> {
    let wanted: Vec<&str> = SIGNATURES
        .iter()
        .filter(|s| reg.get(s.code).is_none_or(|c| c.severity >= q.min))
        .map(|s| s.pattern)
        .chain([KILLED, GAVE_UP])
        .collect();
    let mut a = base_args(q);
    a.extend(["--grep".into(), wanted.join("|")]);
    a.extend(LOGGED_BY.iter().map(|s| s.to_string()));
    a
}

/// journalctl matches: the kernel's lines, a memory guard's, or systemd giving up on a service.
const LOGGED_BY: &[&str] = &[
    "_TRANSPORT=kernel",
    "+",
    "_SYSTEMD_UNIT=earlyoom.service",
    "+",
    "_SYSTEMD_UNIT=systemd-oomd.service",
    "+",
    "UNIT_RESULT=start-limit-hit",
];

/// The `journalctl` arguments that follow, from now on, the lines [`parse_line`] and
/// [`apps::one`] make a problem of: closed for memory (SYS-003), a service given up on
/// (SYS-010), an app that crashed, and the kernel's that `reg` says to tell about.
pub fn follow_args(reg: &Registry) -> Vec<String> {
    let told = |s: &&Signature| reg.get(s.code).is_some_and(|c| c.remedy.notify);
    let wanted: Vec<&str> = [KILLED, GAVE_UP, apps::LINE, BAR_RESTARTED]
        .into_iter()
        .chain(SIGNATURES.iter().filter(told).map(|s| s.pattern))
        .collect();
    let mut a: Vec<String> = ["--no-pager", "-q", "-f", "-n", "0", "-o", "json", "--all"]
        .map(String::from)
        .to_vec();
    a.push(format!("{FIELDS},{}", apps::DUMP_FIELDS));
    a.extend(["--grep".into(), wanted.join("|")]);
    a.extend(LOGGED_BY.iter().map(|s| s.to_string()));
    a.extend(["+", apps::DUMPED, "+", "USER_UNIT=uq-shell.service"].map(String::from));
    a
}

/// Everything in `q`'s time. Nothing is read when `q` asks for another area.
pub fn read(q: &Query, reg: &Registry) -> Vec<Entry> {
    let wants = |a: &str| {
        q.only
            .as_deref()
            .is_none_or(|o| area(o).eq_ignore_ascii_case(a))
    };
    let mut out = Vec::new();
    if wants("SYS") {
        let mut closed = HashSet::new();
        out.extend(
            journalctl(&args(q, reg))
                .lines()
                .filter_map(|l| parse_line(l, reg, &mut closed)),
        );
        out.extend(boots::read(q, reg));
    }
    if wants("CRASH") {
        out.extend(apps::read(q, reg));
    }
    out
}

#[cfg(test)]
mod tests;
