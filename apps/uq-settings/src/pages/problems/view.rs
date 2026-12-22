//! What the Problems page shows, made from what was read: crashes folded together, one entry per
//! problem, what was hidden, and the services that stopped.

use serde_json::{Value, json};
use uq_core::diag::crash::{Crash, Kind};
use uq_core::diag::fix::Fixed;
use uq_core::diag::journal::{self, Entry};
use uq_core::diag::services::Service;
use uq_core::diag::{Registry, Severity};

use super::hidden::Hidden;
use crate::registry;

/// An app's crash the system noted this close to a crash report of its own is the same one.
const SAME_CRASH_SECS: i64 = 120;

/// Whether `a` and `b` are the same thing crashing in the same place.
pub fn same_crash(a: &Crash, b: &Crash) -> bool {
    a.kind == b.kind && a.reason == b.reason && a.place.first() == b.place.first()
}

/// The crashes to show, newest first: each kind once, with how often it happened.
fn crash_groups(crashes: &[Crash], reg: &Registry) -> Vec<Value> {
    let mut groups: Vec<Vec<&Crash>> = Vec::new();
    for c in crashes.iter().filter(|c| !c.dismissed) {
        match groups.iter_mut().find(|g| same_crash(g[0], c)) {
            Some(g) => g.push(c),
            None => groups.push(vec![c]),
        }
    }
    groups
        .into_iter()
        .map(|mut g| {
            g.sort_by_key(|c| std::cmp::Reverse(c.time));
            let c = g[0];
            json!({
                "id": c.id,
                "time": c.time,
                "first": g[g.len() - 1].time,
                "count": g.len(),
                "code": c.code,
                "title": c.title(),
                "reason": c.reason,
                "place": c.place,
                "kind": c.kind,
                "fix": reg.get(c.code).map_or("", |x| x.fix.as_str()),
            })
        })
        .collect()
}

/// What a problem is hidden under: it stays hidden when it happens again.
pub fn problem_key(e: &Entry) -> String {
    format!("{}|{}", e.code.as_deref().unwrap_or_default(), e.source)
}

/// A service is hidden for this time it stopped only.
pub fn service_key(s: &Service) -> String {
    format!("{}|{}", s.unit, s.since)
}

fn problem_json(e: &Entry, reg: &Registry) -> Value {
    let code = e.code.as_deref().and_then(|c| reg.get(c));
    let page = code
        .and_then(|c| c.page.as_deref())
        .and_then(registry::find);
    json!({
        "key": problem_key(e),
        "time": e.time_us / 1_000_000,
        "first": e.first_us / 1_000_000,
        "count": e.count,
        "code": e.code,
        "severity": e.severity.as_str(),
        "source": e.source,
        "message": e.message,
        "title": code.map_or("", |c| c.title.as_str()),
        "means": code.map_or("", |c| c.means.as_str()),
        "fix": code.map_or("", |c| c.fix.as_str()),
        "owner": code.map_or("", |c| c.owner.as_str()),
        "button": code.filter(|c| c.remedy.runs()).map_or("", |c| c.remedy.label()),
        "ask": code.and_then(|c| c.remedy.ask.as_deref()).unwrap_or_default(),
        "command": code.and_then(|c| c.remedy.command.as_deref()).unwrap_or_default(),
        // An app's own page isn't one of uQ's: ProblemsPage.qml knows whether it is installed.
        "page": code.and_then(|c| c.page.as_deref()).unwrap_or_default(),
        "pageName": page.map_or("", |p| p.name),
    })
}

/// `entries` without the problems that were fixed after they were last logged.
pub fn not_fixed(entries: Vec<Entry>, fixed: &Fixed) -> Vec<Entry> {
    let over = |e: &Entry| {
        e.code
            .as_deref()
            .is_some_and(|c| fixed.since(c, e.time_us / 1_000_000))
    };
    entries.into_iter().filter(|e| !over(e)).collect()
}

/// Whether the system's note of an app crashing is about a crash that has its own report.
fn has_report(e: &Entry, crashes: &[Crash]) -> bool {
    e.code.as_deref() == Some("CRASH-006")
        && crashes.iter().any(|c| {
            matches!(&c.kind, Kind::Program(p) if *p == e.source)
                && (c.time - e.time_us / 1_000_000).abs() <= SAME_CRASH_SECS
        })
}

/// The page's state from what was read.
pub fn state(
    crashes: &[Crash],
    entries: Vec<Entry>,
    stopped: &[Service],
    hidden: &Hidden,
    reg: &Registry,
    hours: u32,
) -> Value {
    let (coded, other): (Vec<Entry>, Vec<Entry>) = entries
        .into_iter()
        .filter(|e| !has_report(e, crashes))
        .partition(|e| e.code.is_some());
    let (aside, shown): (Vec<Entry>, Vec<Entry>) = journal::group(coded)
        .into_iter()
        .partition(|e| hidden.has(&problem_key(e)));
    let errors = shown
        .iter()
        .filter(|e| e.severity >= Severity::Error)
        .count();
    let list = |v: &[Entry]| v.iter().map(|e| problem_json(e, reg)).collect::<Vec<_>>();
    let (services_aside, services): (Vec<&Service>, Vec<&Service>) =
        stopped.iter().partition(|s| hidden.has(&service_key(s)));
    let service = |s: &&Service| {
        let mut v = json!(s);
        v["key"] = service_key(s).into();
        v
    };
    json!({
        "hours": hours,
        "crashes": crash_groups(crashes, reg),
        "problems": list(&shown),
        "hidden": list(&aside),
        "services": services.iter().map(service).collect::<Vec<_>>(),
        "hiddenServices": services_aside.iter().map(service).collect::<Vec<_>>(),
        "errors": errors,
        "other": other.iter().map(|e| e.count).sum::<u32>(),
    })
}
