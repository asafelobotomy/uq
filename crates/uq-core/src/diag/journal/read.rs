//! Running `journalctl`: which lines are asked for, and the reads put together.

use std::collections::HashSet;
use std::time::Duration;

use super::super::report::{run_capped, run_for};
use super::super::{Registry, system};
use super::*;

/// The journal fields an [`Entry`] is made of. Asking for only these makes a line a third as long.
pub(crate) const FIELDS: &str = "--output-fields=MESSAGE,PRIORITY,_SYSTEMD_USER_UNIT,_SYSTEMD_UNIT,SYSLOG_IDENTIFIER,_BOOT_ID,_PID";
/// A code in a line, or a script error in one of Settings' screens (see `script_error`): what is
/// looked for in the whole journal. An upper-case letter makes journalctl match case.
const CODED: &str =
    r"\[[A-Z][A-Z0-9]*-[0-9]{3}\]|/uq/settings/.*(Type|Reference|Range|Syntax)Error: ";
/// How long reading the journal may take.
const READ_TIMEOUT: Duration = Duration::from_secs(10);
/// The most output kept from one `journalctl`: its end, so what a very long journal loses is its
/// oldest.
const MAX_JOURNAL: usize = 16 * 1024 * 1024;

/// The `journalctl` arguments for every coded line this user may read, whoever logged it: an app
/// uQ started (its own scope), one the bus started, or a system service such as scdrd.
pub fn coded_args(q: &Query) -> Vec<String> {
    let mut a = base_args(q);
    a.push("--grep".into());
    a.push(CODED.into());
    a
}

/// The `journalctl` arguments that follow, from now on, the lines with one of `codes`.
pub fn follow_args(codes: &[&str]) -> Vec<String> {
    let mut a: Vec<String> = ["--no-pager", "-q", "-f", "-n", "0", "-o", "json", FIELDS]
        .map(String::from)
        .to_vec();
    a.extend(["--grep".into(), format!(r"\[({})\]", codes.join("|"))]);
    a
}

/// The `journalctl` arguments for `q` over `units`.
pub fn args(q: &Query, units: &[String]) -> Vec<String> {
    let mut a = user_args(q);
    for u in units {
        a.push("-u".into());
        a.push(u.clone());
    }
    a
}

/// The `journalctl` arguments for `q` over syslog `identifiers` (a second read: journalctl
/// would AND `-t` with `-u`).
pub fn identifier_args(q: &Query, identifiers: &[String]) -> Vec<String> {
    let mut a = user_args(q);
    for i in identifiers {
        a.push("-t".into());
        a.push(i.clone());
    }
    a
}

fn user_args(q: &Query) -> Vec<String> {
    let mut a = vec!["--user".into()];
    a.extend(base_args(q));
    a
}

/// JSON lines, oldest first, in `q`'s time. Not `-r` (nor `-n`, which means it with `--grep`):
/// read backwards, journalctl stops at the first line from before `--since`, and a start of the
/// computer whose clock was wrong at first, as after it froze or lost power, has some.
pub(crate) fn base_args(q: &Query) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--no-pager".into(),
        "-q".into(),
        "-o".into(),
        "json".into(),
        FIELDS.into(),
    ];
    a.extend(span_args(q.since.as_deref(), q.until.as_deref()));
    a
}

/// `--since`/`--until`; this boot without a start.
pub(crate) fn span_args(since: Option<&str>, until: Option<&str>) -> Vec<String> {
    let mut a = match since {
        Some(s) => vec!["--since".into(), s.into()],
        None => vec!["-b".to_string()],
    };
    if let Some(u) = until {
        a.push("--until".into());
        a.push(u.into());
    }
    a
}

/// What `journalctl` says to `args`. It exits 1 when no entry matches: no lines, not a failure.
pub(crate) fn journalctl(args: &[String]) -> String {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    run_capped("journalctl", &a, READ_TIMEOUT, true, MAX_JOURNAL).unwrap_or_default()
}

/// Read the journal. An error only when `journalctl` can't run at all; no lines is `Ok(vec![])`.
pub fn read(q: &Query, reg: &Registry) -> std::io::Result<Vec<Entry>> {
    if which("journalctl").is_none() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "journalctl isn't installed",
        ));
    }
    // Another program's `[ABC-123]` isn't one of ours.
    let known = |e: &Entry| e.code.as_deref().is_some_and(|c| reg.get(c).is_some());
    let mut all: Vec<Entry> = parse(&journalctl(&coded_args(q)), reg, q)
        .into_iter()
        .filter(known)
        .collect();
    if !q.coded_only && q.only.is_none() {
        let mut out = journalctl(&args(q, reg.units()));
        if !reg.identifiers().is_empty() {
            out.push('\n');
            out.push_str(&journalctl(&identifier_args(q, reg.identifiers())));
        }
        all.extend(parse(&out, reg, q));
    }
    all.extend(system::read(q, reg).into_iter().filter(|e| keep(e, q)));
    Ok(merge_reads(all, q.limit))
}

/// The reads as one, oldest first: a line several matched once, and the newest `limit`.
pub(super) fn merge_reads(mut entries: Vec<Entry>, limit: usize) -> Vec<Entry> {
    entries.sort_by_key(|e| e.time_us);
    let mut seen = HashSet::new();
    entries.retain(|e| seen.insert((e.time_us, e.message.clone())));
    let extra = entries.len().saturating_sub(limit);
    entries.drain(..extra);
    entries
}

fn which(program: &str) -> Option<std::path::PathBuf> {
    std::env::var_os("PATH")?
        .to_str()?
        .split(':')
        .map(|d| std::path::Path::new(d).join(program))
        .find(|p| p.is_file())
}

/// Raw lines (for a report's attachment): `journalctl --user -o short-iso` over uQ's units,
/// then the apps' syslog identifiers.
pub fn read_text_all(since: &str, until: Option<&str>, reg: &Registry, limit: usize) -> String {
    read_text_flags(since, until, reg.units(), reg.identifiers(), limit)
}

/// [`read_text_all`] for one app's units and identifiers.
pub fn read_text_of(since: &str, units: &[String], ids: &[String], limit: usize) -> String {
    read_text_flags(since, None, units, ids, limit)
}

fn read_text_flags(
    since: &str,
    until: Option<&str>,
    units: &[String],
    ids: &[String],
    limit: usize,
) -> String {
    let flags = |flag: &str, names: &[String]| -> Vec<String> {
        names
            .iter()
            .flat_map(|n| [flag.to_string(), n.clone()])
            .collect()
    };
    // Without a match journalctl would give the whole journal.
    [("-u", units), ("-t", ids)]
        .iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(flag, names)| read_text(since, until, &flags(flag, names), limit))
        .collect()
}

fn read_text(since: &str, until: Option<&str>, matches: &[String], limit: usize) -> String {
    let mut a: Vec<String> = ["--user", "--no-pager", "-q", "-o", "short-iso", "-n"]
        .map(String::from)
        .to_vec();
    a.push(limit.to_string());
    a.extend(span_args(Some(since), until));
    a.extend(matches.iter().cloned());
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    run_for("journalctl", &a, READ_TIMEOUT, true)
        .map(|o| strip_ansi(&o))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(t: i64, m: &str) -> Entry {
        Entry {
            time_us: t,
            first_us: t,
            source: "bindle".into(),
            severity: Severity::Warn,
            code: None,
            message: m.into(),
            count: 1,
        }
    }

    #[test]
    fn the_reads_merge_oldest_first_once_each() {
        let got = merge_reads(
            vec![e(3, "c"), e(1, "a"), e(3, "d"), e(3, "c"), e(2, "b")],
            3,
        );
        let msgs: Vec<&str> = got.iter().map(|x| x.message.as_str()).collect();
        assert_eq!(msgs, ["b", "c", "d"]);
    }

    #[test]
    fn coded_lines_come_from_the_whole_journal() {
        let q = Query {
            since: Some("-24h".into()),
            ..Query::default()
        };
        let a = coded_args(&q);
        // Either loses lines when the clock was wrong for a while (see `base_args`).
        assert!(!a.iter().any(|x| x == "-r" || x == "-n"), "{a:?}");
        assert!(!a.contains(&"--user".to_string()), "{a:?}");
        let a = args(&q, &["uqd.service".to_string()]);
        assert_eq!(a[0], "--user");
        assert_eq!(a[a.len() - 2..], ["-u", "uqd.service"]);
        let re = Regex::new(CODED).unwrap();
        assert!(re.is_match("scdr: [SCDR-017] x"));
        assert!(
            re.is_match("qrc:/qt/qml/org/uq/settings/qml/pages/A.qml:29: TypeError: Cannot call")
        );
        assert!(!re.is_match("array[3] [hypr-003]"));
    }

    #[test]
    fn a_long_output_keeps_its_end() {
        let out = run_capped("seq", &["1", "20000"], Duration::from_secs(10), false, 1000).unwrap();
        assert!(out.ends_with("19999\n20000\n"), "{}", out.len());
        assert!(out.len() <= 1000);
    }
}
