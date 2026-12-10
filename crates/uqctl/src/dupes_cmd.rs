//! `uqctl duplicates`: apps installed more than once (uq_core::dupe_apps), as Settings ›
//! Problems lists them.

use std::process::ExitCode;

use uq_core::dupe_apps::{self, Group, Record, Sources};
use uq_core::paths::Paths;

fn lines(g: &Group) -> Vec<String> {
    let times = match g.copies.len() {
        2 => "twice".to_string(),
        n => format!("{n} times"),
    };
    let mut out = vec![format!("{} is installed {times}:", g.name)];
    for c in &g.copies {
        let i = &c.install;
        let v = if i.version.is_empty() {
            "version unknown".to_string()
        } else {
            i.version.clone()
        };
        out.push(format!(
            "  {} {} ({}, {v}){}",
            if c.best { "keep  " } else { "remove" },
            i.id,
            c.label,
            if i.verified {
                ", verified developer"
            } else {
                ""
            }
        ));
        if c.best {
            c.why
                .iter()
                .for_each(|w| out.push(format!("           {w}")));
        }
    }
    out
}

pub fn run(json: bool, all: bool) -> ExitCode {
    let state = Paths::from_env()
        .state_file
        .parent()
        .map(|p| p.to_path_buf());
    let rec = state.as_deref().map(Record::load).unwrap_or_default();
    let found = dupe_apps::scan(&Sources::from_env());
    let (shown, ignored) = if all {
        (found, 0)
    } else {
        dupe_apps::listed(found, &rec)
    };
    if json {
        let v = serde_json::json!({ "groups": shown, "ignored": ignored });
        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        return ExitCode::SUCCESS;
    }
    if shown.is_empty() {
        println!("No app is installed more than once.");
    }
    for g in &shown {
        lines(g).iter().for_each(|l| println!("{l}"));
        println!();
    }
    if ignored > 0 {
        println!(
            "{ignored} set aside in Settings › Problems (`uqctl duplicates --all` lists them too)."
        );
    }
    ExitCode::SUCCESS
}
