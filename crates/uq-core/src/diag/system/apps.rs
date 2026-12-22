//! Apps that crashed, from what systemd-coredump logged: any program, not only the ones with
//! uQ's own crash reports. Left out: helpers an app doesn't need, programs being developed, a
//! command run inside another app (a terminal, an editor), and what falls over because the
//! session is ending.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::super::Registry;
use super::super::journal::{Entry, Query, base_args, field, journalctl};
use super::entry;

/// systemd-coredump's "a process crashed" and systemd's "a unit stopped".
pub(super) const DUMPED: &str = "MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1";
const STOPPED: &str = "MESSAGE_ID=9d1aaa27d60140bd96365438aad20286";
/// How systemd-coredump's line about a crash starts.
pub(super) const LINE: &str = r"^Process [0-9]+ \(.*\) of user [0-9]+ ";
/// What it says beside its message.
pub(super) const DUMP_FIELDS: &str =
    "COREDUMP_EXE,COREDUMP_SIGNAL_NAME,COREDUMP_USER_UNIT,COREDUMP_UNIT";
const SESSION: &str = "USER_UNIT=graphical-session.target";
/// A crash this long before the session is seen to end, or after, is part of its ending.
const BEFORE_END_US: i64 = 5_000_000;
const AFTER_END_US: i64 = 60_000_000;

/// The name of the program at `exe`.
pub fn name_of(exe: &str) -> String {
    let exe = exe.trim_end_matches(" (deleted)");
    exe.rsplit('/').next().unwrap_or(exe).to_string()
}

/// Whether a crash of `exe`, which ran in `unit`, isn't an app of the person's crashing.
pub fn is_noise(exe: &str, unit: &str) -> bool {
    let name = name_of(exe).to_lowercase();
    // Quickshell writes its own report (diag::crash).
    if name.contains("crashpad") || ["quickshell", "qs"].contains(&name.as_str()) {
        return true;
    }
    let developed = [
        "/build/",
        "/target/",
        "/dist/",
        "/node_modules/",
        "worktrees/",
        "/flatpak/runtime/",
    ];
    if developed.iter().any(|d| exe.contains(d))
        || (exe.starts_with("/tmp/") && !exe.starts_with("/tmp/.mount_"))
    {
        return true;
    }
    // An installed program in another app's scope: something run in a terminal or an editor.
    let scope = unit.to_lowercase();
    exe.starts_with("/usr/")
        && scope.starts_with("app-")
        && !name
            .split(['-', '_', '.'])
            .any(|w| (w.len() >= 4 || w == name) && scope.contains(w))
}

/// Where it stopped, from the stack systemd-coredump logged (`#3  0x… name (lib.so + 0x1)`): the
/// first function that says something, else the first library that isn't the C library.
pub fn place(stack: &str) -> Option<String> {
    static FRAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*#\d+\s+0x[0-9a-f]+ (\S+) \(([^ )]+)").unwrap());
    const MACHINERY: &[&str] = &[
        "raise",
        "abort",
        "__pthread",
        "__cxa_",
        "_ZSt9terminate",
        "QMessageLogger",
        "__libc_message",
    ];
    let frames: Vec<(String, String)> = stack
        .lines()
        .filter_map(|l| FRAME.captures(l))
        .map(|c| (c[1].to_string(), name_of(&c[2])))
        .collect();
    let named = frames
        .iter()
        .find(|(f, _)| f != "n/a" && !MACHINERY.iter().any(|m| f.contains(m)));
    named.map(|(f, lib)| format!("{f} ({lib})")).or_else(|| {
        frames
            .iter()
            .find(|(_, lib)| !lib.starts_with("libc.so"))
            .map(|(_, lib)| lib.clone())
    })
}

fn time(v: &Value) -> i64 {
    field(v, "__REALTIME_TIMESTAMP")
        .and_then(|t| t.parse().ok())
        .unwrap_or(0)
}

/// The crashes in `text` (the journal's coredump lines, and the ends of graphical sessions).
pub fn parse(text: &str, reg: &Registry) -> Vec<Entry> {
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let (dumps, ends): (Vec<&Value>, Vec<&Value>) =
        lines.iter().partition(|v| v.get("COREDUMP_EXE").is_some());
    let ends: Vec<i64> = ends.into_iter().map(time).collect();
    let mut out = Vec::new();
    for v in dumps {
        let exe = field(v, "COREDUMP_EXE").unwrap_or_default();
        let unit = field(v, "COREDUMP_USER_UNIT")
            .or_else(|| field(v, "COREDUMP_UNIT"))
            .unwrap_or_default();
        let name = name_of(&exe);
        // When Hyprland crashes the session ends because of it, not the other way round.
        let desktop = name == "Hyprland";
        let before = if desktop { 0 } else { BEFORE_END_US };
        let t = time(v);
        if is_noise(&exe, &unit)
            || ends
                .iter()
                .any(|end| (end - before..end + AFTER_END_US).contains(&t))
        {
            continue;
        }
        let signal = field(v, "COREDUMP_SIGNAL_NAME").unwrap_or_else(|| "a crash".into());
        let mut message = format!("{name} stopped on {signal}");
        if let Some(p) = field(v, "MESSAGE").as_deref().and_then(place) {
            message.push_str(&format!(" in {p}"));
        }
        let code = if desktop { "CRASH-007" } else { "CRASH-006" };
        out.push(entry(v, code, &name, message, reg));
    }
    out
}

/// The crash one journal line tells of. Whether the session was ending isn't known yet.
pub fn one(line: &str, reg: &Registry) -> Option<Entry> {
    if !line.contains("COREDUMP_EXE") {
        return None;
    }
    parse(line, reg).pop()
}

pub(super) fn read(q: &Query, reg: &Registry) -> Vec<Entry> {
    let mut a: Vec<String> = base_args(q)
        .into_iter()
        .filter(|x| !x.starts_with("--output-fields"))
        .collect();
    a.push(format!("--output-fields=MESSAGE,{DUMP_FIELDS}"));
    // Without it a long message, as a stack is, comes back empty.
    a.push("--all".into());
    a.extend([DUMPED, "+", STOPPED, SESSION].map(String::from));
    parse(&journalctl(&a), reg)
}
