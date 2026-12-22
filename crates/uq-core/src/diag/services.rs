//! Background services that stopped and stayed stopped (`systemctl --failed`), the person's own
//! and the system's, and starting one again. systemd is asked through `systemctl`, which also
//! brings up the password prompt a system service needs.

use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::report::{run, run_for};

/// A service that is in systemd's "failed" state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Service {
    /// `notifd.service`.
    pub unit: String,
    /// Runs for the whole computer rather than for this person.
    pub system: bool,
    /// What it calls itself, or its unit's name.
    pub name: String,
    /// Why it stopped, in plain words.
    pub why: String,
    /// When, in seconds since the epoch; 0 when systemd doesn't say.
    pub since: i64,
}

/// As `systemctl list-units -o json` has it.
#[derive(Deserialize)]
struct Listed {
    unit: String,
    #[serde(default)]
    description: String,
}

/// A failure this close to the end of a graphical session came from its ending.
const ENDING_SECS: i64 = 30;
/// A system service waits for a password.
const START_TIMEOUT: Duration = Duration::from_secs(300);

/// systemd's `Result` in plain words.
pub fn why(result: &str) -> &'static str {
    match result {
        "exit-code" => "It stopped with an error",
        "start-limit-hit" => "It kept stopping, so it isn't being started any more",
        "timeout" => "It took too long to start or stop",
        "core-dump" => "It crashed",
        "signal" => "It was made to stop",
        "oom-kill" => "It was closed because memory ran out",
        "watchdog" => "It stopped answering",
        "dependency" => "Something it needs didn't start",
        "resources" => "It couldn't get something it needs to run",
        "protocol" => "It didn't start up the way it should",
        _ => "It stopped",
    }
}

/// Whether a unit is a service somebody set up: not a program that was started once (an app, a
/// command, something the bus started), nor a part of the hardware or the file system.
pub fn is_service(unit: &str) -> bool {
    (unit.ends_with(".service") || unit.ends_with(".timer") || unit.ends_with(".socket"))
        && !["app-", "run-", "dbus-:", "systemd-coredump@"]
            .iter()
            .any(|p| unit.starts_with(p))
}

/// `systemctl show` output: one block of `Key=Value` lines per unit.
fn blocks(text: &str) -> Vec<HashMap<&str, &str>> {
    text.split("\n\n")
        .map(|b| b.lines().filter_map(|l| l.split_once('=')).collect())
        .filter(|m: &HashMap<_, _>| !m.is_empty())
        .collect()
}

/// `@1797878580` as systemd writes it with `--timestamp=unix`.
fn unix(s: Option<&&str>) -> i64 {
    s.and_then(|s| s.trim_start_matches('@').parse().ok())
        .unwrap_or(0)
}

/// The failed services in `listed` (`list-units -o json`), told more about by `shown` (`show`).
pub fn parse(listed: &str, shown: &str, system: bool) -> Vec<Service> {
    let blocks = blocks(shown);
    let about: HashMap<&str, &HashMap<&str, &str>> = blocks
        .iter()
        .filter_map(|b| b.get("Id").map(|id| (*id, b)))
        .collect();
    // When the last graphical session ended: what stopped then hasn't gone wrong.
    let ended = about
        .get("graphical-session.target")
        .map_or(0, |b| unix(b.get("InactiveEnterTimestamp")));
    let mut out: Vec<Service> = serde_json::from_str::<Vec<Listed>>(listed)
        .unwrap_or_default()
        .into_iter()
        .filter(|l| is_service(&l.unit))
        .map(|l| {
            let b = about.get(l.unit.as_str());
            let get = |k: &str| b.and_then(|b| b.get(k)).copied().unwrap_or_default();
            Service {
                why: why(get("Result")).into(),
                since: unix(Some(&get("InactiveEnterTimestamp"))),
                name: if l.description.is_empty() {
                    l.unit.clone()
                } else {
                    l.description
                },
                unit: l.unit,
                system,
            }
        })
        .filter(|s| ended == 0 || (s.since - ended).abs() > ENDING_SECS)
        .collect();
    out.sort_by(|a, b| b.since.cmp(&a.since).then_with(|| a.unit.cmp(&b.unit)));
    out
}

fn scope(system: bool) -> &'static str {
    if system { "--system" } else { "--user" }
}

fn read_one(system: bool) -> Vec<Service> {
    let list = [
        scope(system),
        "list-units",
        "--state=failed",
        "--no-pager",
        "-o",
        "json",
    ];
    let Some(listed) = run("systemctl", &list) else {
        return Vec::new();
    };
    let units: Vec<String> = serde_json::from_str::<Vec<Listed>>(&listed)
        .unwrap_or_default()
        .into_iter()
        .map(|l| l.unit)
        .collect();
    if units.is_empty() {
        return Vec::new();
    }
    let mut show = vec![
        scope(system),
        "show",
        "--timestamp=unix",
        "-p",
        "Id,Result,InactiveEnterTimestamp",
        "--",
    ];
    show.extend(units.iter().map(String::as_str));
    if !system {
        show.push("graphical-session.target");
    }
    let shown = run("systemctl", &show).unwrap_or_default();
    parse(&listed, &shown, system)
}

/// Every failed service, this person's first.
pub fn read() -> Vec<Service> {
    let mut out = read_one(false);
    out.extend(read_one(true));
    out
}

/// Start `unit` again. The error is for a person.
pub fn start_again(unit: &str, system: bool) -> Result<(), String> {
    if !is_service(unit) || unit.starts_with('-') {
        return Err(format!("{unit} isn't a service"));
    }
    if !system {
        // One that kept stopping is refused until its count is cleared. root's is cleared by the
        // start itself being asked for by an administrator.
        let _ = run("systemctl", &["--user", "reset-failed", "--", unit]);
    }
    let start = [scope(system), "--no-block", "restart", "--", unit];
    run_for("systemctl", &start, START_TIMEOUT, false)
        .map(|_| ())
        .ok_or_else(|| "it couldn't be started again".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTED: &str = r#"[
      {"unit":"notifd.service","load":"loaded","active":"failed","sub":"failed","description":"notifd notification daemon"},
      {"unit":"uqportal.service","load":"loaded","active":"failed","sub":"failed","description":"uQportal"},
      {"unit":"app-dolphin@1.service","load":"loaded","active":"failed","sub":"failed","description":"Dolphin"},
      {"unit":"odd.service","load":"loaded","active":"failed","sub":"failed","description":""}]"#;
    const SHOWN: &str = "Result=start-limit-hit\nId=notifd.service\nInactiveEnterTimestamp=@1000\n\nResult=exit-code\nId=uqportal.service\nInactiveEnterTimestamp=@505\n\nResult=success\nId=graphical-session.target\nInactiveEnterTimestamp=@500\n";

    #[test]
    fn failed_services_say_why_and_leave_out_the_sessions_end() {
        let s = parse(LISTED, SHOWN, false);
        let units: Vec<&str> = s.iter().map(|s| s.unit.as_str()).collect();
        // The app was started once, and uqportal went down with the session.
        assert_eq!(units, ["notifd.service", "odd.service"]);
        assert_eq!(s[0].name, "notifd notification daemon");
        assert!(s[0].why.contains("kept stopping"));
        assert_eq!(s[0].since, 1000);
        assert_eq!((s[1].name.as_str(), s[1].since), ("odd.service", 0));
        assert!(parse("", "", true).is_empty());
    }

    #[test]
    fn only_services_are_started() {
        for bad in ["", "--now.service", "home.mount", "app-x.service"] {
            assert!(start_again(bad, false).is_err(), "{bad}");
        }
    }
}
