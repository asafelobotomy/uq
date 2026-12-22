//! The report about one app (`uqctl report --app oysterav`): the same report for every app, with
//! its own problems, crashes and log, and what each of its codes means.

use super::*;
use crate::diag::App;
use crate::diag::crash::{Kind, scan};

/// How far back an app's report looks: people report a problem days after it began.
const DAYS: i64 = 7;
/// The crashes listed, newest first; the newest comes with its backtrace.
const CRASHES: usize = 5;

/// What a report on one app has besides the usual.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AppPart {
    pub name: String,
    /// The app's crashes, newest first.
    pub crashes: Vec<Crash>,
}

/// Letters and digits only, lower case: `AV-Morning-Star` and `av_morning_star` are one name.
fn plain(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The app people mean by `name`: its name, its list's file name, its prefix, or a program of its.
pub fn find_app<'a>(reg: &'a Registry, name: &str) -> Option<&'a App> {
    let want = plain(name);
    let apps = reg.apps();
    apps.iter()
        .find(|a| [&a.name, &a.id, &a.prefix].iter().any(|n| plain(n) == want))
        .or_else(|| {
            apps.iter()
                .find(|a| a.identifiers.iter().any(|i| plain(i) == want))
        })
}

/// Whether `c` is one of `app`'s: its program is one of the app's names (`emobie-inputd` is
/// emobie's), or it is the app's Quickshell part.
fn is_of(c: &Crash, app: &App) -> bool {
    match &c.kind {
        Kind::Program(p) => {
            app.identifiers.iter().any(|i| i == p)
                || p == &app.id
                || p.strip_prefix(app.id.as_str())
                    .is_some_and(|rest| rest.starts_with(['-', '_']))
        }
        Kind::App(folder) => {
            plain(folder) == plain(&app.id) || c.kind.label().starts_with(&app.name)
        }
        _ => false,
    }
}

/// Read everything for a report on `app`.
pub fn gather_app(
    app: &App,
    reg: &Registry,
    paths: &Paths,
    dirs: &crate::diag::crash::Dirs,
    redact: &Redactor,
) -> Input {
    let crashes: Vec<Crash> = scan(dirs)
        .into_iter()
        .filter(|c| is_of(c, app))
        .take(CRASHES)
        .map(|mut c| {
            c.reason = redact.apply(&c.reason);
            c.place = c.place.iter().map(|p| redact.apply(p)).collect();
            c
        })
        .collect();
    let made = crate::clock::now_secs();
    let since = iso(made - DAYS * 24 * 3600);
    let q = Query {
        since: Some(since.clone()),
        min: Severity::Info,
        only: Some(app.prefix.clone()),
        ..Query::default()
    };
    let mut input = gather_common(made, reg, paths, redact, &q);
    // The app's own package, and what every app stands on.
    let own = [plain(&app.id), plain(&app.name)];
    input.packages.retain(|p| {
        let name = p.split(' ').next().unwrap_or_default();
        !is_app_package(name) || own.contains(&plain(base_name(name)))
    });
    input.stopped.retain(|s| {
        let unit = s.split(' ').next().unwrap_or_default();
        app.units.iter().any(|u| u == unit) || unit.starts_with(&app.id)
    });
    input.changes.clear();
    input.backtrace = crashes
        .first()
        .and_then(backtrace_of)
        .map(|b| redact.apply(&b));
    input.journal = redact.apply(&journal::read_text_of(
        &since,
        &app.units,
        &app.identifiers,
        400,
    ));
    input.app = Some(AppPart {
        name: app.name.clone(),
        crashes,
    });
    input
}

/// The report's opening for an app: its crashes, which codes were logged and what each means.
pub(super) fn render_head(o: &mut String, part: &AppPart, problems: &[Entry], reg: &Registry) {
    o.push_str(&format!("# {} — problem report\n\n", part.name));
    let mut seen: Vec<&str> = Vec::new();
    for e in problems {
        if let Some(c) = e.code.as_deref()
            && !seen.contains(&c)
        {
            seen.push(c);
        }
    }
    for c in seen.iter().filter_map(|c| reg.get(c)) {
        o.push_str(&format!("- **{}** {}: {}\n", c.id, c.title, c.means));
    }
    for c in &part.crashes {
        o.push_str(&format!(
            "- **Crash** {} `{}`: {}{}\n",
            iso(c.time),
            c.id,
            c.reason,
            c.place
                .first()
                .map(|p| format!(" in {p}"))
                .unwrap_or_default()
        ));
    }
    if seen.is_empty() && part.crashes.is_empty() {
        o.push_str(&format!(
            "- No problem or crash of {} was recorded in the last {DAYS} days.\n",
            part.name
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const LIST: &str = r#"
app = "noti-fi"
units = ["notifd.service"]
identifiers = ["notify"]
[[code]]
id = "NOTIFI-001"
severity = "warn"
title = "A sound didn't play"
means = "The sound file is missing."
fix = "Pick another sound."
"#;

    fn registry() -> Registry {
        let mut r = Registry::builtin().clone();
        r.add(LIST, "noti-fi").unwrap();
        r
    }

    fn crash(kind: Kind) -> Crash {
        Crash {
            id: "x-1-2".into(),
            time: 1,
            code: kind.code(),
            kind,
            reason: "boom".into(),
            place: vec!["src/a.rs:3".into()],
            qs_dir: None,
            dir: PathBuf::from("/x"),
            reported: false,
            dismissed: false,
        }
    }

    #[test]
    fn an_app_is_found_by_any_of_its_names() {
        let r = registry();
        for name in ["noti-fi", "Notifi", "NOTIFI", "notify"] {
            assert_eq!(find_app(&r, name).unwrap().id, "noti-fi", "{name}");
        }
        assert!(find_app(&r, "nope").is_none());
    }

    #[test]
    fn crashes_go_to_the_app_they_are_from() {
        let r = registry();
        let app = find_app(&r, "noti-fi").unwrap();
        let of = |k| is_of(&crash(k), app);
        assert!(of(Kind::App("notifd".into())));
        assert!(of(Kind::Program("notify".into())));
        assert!(of(Kind::Program("noti-fi-helper".into())));
        assert!(!of(Kind::Program("noti-first".into())));
        assert!(!of(Kind::Program("uqd".into())));
        assert!(!of(Kind::Shell));
    }

    #[test]
    fn the_report_says_what_its_codes_mean() {
        let r = registry();
        let entry = Entry {
            time_us: 1,
            first_us: 1,
            source: "notifd".into(),
            severity: Severity::Warn,
            code: Some("NOTIFI-001".into()),
            message: "[NOTIFI-001] gone".into(),
            count: 1,
        };
        let mut input = Input {
            app: Some(AppPart {
                name: "noti-fi".into(),
                crashes: vec![crash(Kind::Program("notify".into()))],
            }),
            problems: vec![entry],
            backtrace: Some("0: main".into()),
            ..Input::default()
        };
        let md = render(&input, &r);
        assert!(md.starts_with("# noti-fi — problem report\n"), "{md}");
        assert!(md.contains("**NOTIFI-001** A sound didn't play: The sound file is missing."));
        assert!(md.contains("`x-1-2`: boom in src/a.rs:3"), "{md}");
        assert!(
            md.contains("in the last 7 days") && md.contains("0: main"),
            "{md}"
        );
        assert!(!md.contains("Last setting changes"), "{md}");
        input.problems.clear();
        input.app.as_mut().unwrap().crashes.clear();
        assert!(render(&input, &r).contains("No problem or crash of noti-fi"));
    }
}
