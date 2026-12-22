//! `uqctl fix CODE`: what the Fix button on Settings › Problems does, from a terminal.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use uq_core::diag::{Code, Registry, code_in, fix};
use uq_core::paths::Paths;

/// What can be done about `c`, one line each, for `uqctl explain` and `uqctl log --summary`.
pub fn ways(c: &Code) -> Vec<String> {
    let r = &c.remedy;
    let mut out = Vec::new();
    if r.runs() {
        out.push(format!("Fix it: uqctl fix {} ({})", c.id, r.label()));
    }
    if let Some(cmd) = &r.command {
        out.push(format!("Run: {cmd}"));
    }
    if let Some(p) = &c.page {
        out.push(format!("Open: uqctl settings {p}"));
    }
    out
}

/// Whether the person says yes. No terminal to ask in is a no.
fn agreed(question: &str) -> bool {
    if !std::io::stdin().is_terminal() {
        eprintln!("uqctl fix: {question} Add --yes to go ahead.");
        return false;
    }
    print!("{question} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_lowercase().as_str(), "y" | "yes")
}

pub fn run(code: &str, yes: bool) -> ExitCode {
    let reg = Registry::installed();
    let id = code_in(code).unwrap_or(code);
    let Some(c) = reg.get(id) else {
        eprintln!("uqctl fix: no code {id} (`uqctl explain` lists them all)");
        return ExitCode::from(2);
    };
    println!("{}: {}", c.id, c.title);
    if !c.remedy.runs() {
        println!("{}", c.fix);
        for w in ways(c) {
            println!("  {w}");
        }
        println!("Nothing was changed: this one needs you.");
        return ExitCode::FAILURE;
    }
    if let Some(q) = &c.remedy.ask
        && !yes
        && !agreed(q)
    {
        println!("Nothing was changed.");
        return ExitCode::FAILURE;
    }
    let paths = Paths::from_env();
    let dir = paths
        .state_file
        .parent()
        .unwrap_or(std::path::Path::new("."));
    match fix::fix(c, dir) {
        Ok(()) => {
            println!("{}: done.", c.remedy.label());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("uqctl fix: {e}");
            println!("{}", c.fix);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_says_what_can_be_done() {
        let reg = Registry::builtin();
        let of = |id: &str| ways(reg.get(id).unwrap());
        assert_eq!(
            of("CLIP-002"),
            ["Fix it: uqctl fix CLIP-002 (Restart the clipboard)"]
        );
        assert_eq!(of("DISPLAY-001"), ["Open: uqctl settings displays"]);
        assert!(of("DISPLAY-004")[0].starts_with("Run: sudo pacman"));
        assert!(of("HYPR-002").is_empty());
    }
}
