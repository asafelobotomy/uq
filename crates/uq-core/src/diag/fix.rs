//! What can be done about a problem, beside the words in its `fix`: a service to restart or a
//! command to run at the push of a button (or by uqd on its own), or a command to copy into a
//! terminal. A code's list says which ([`Remedy`]); lists belong to root, and a button only ever
//! runs what the list has, as the person, never through a shell.
//!
//! What was fixed, and when, is kept in `~/.local/state/uq/problems-fixed.json`: a problem fixed
//! after it was last logged is over, and comes back only when it is logged again.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{Code, Severity, services};

/// A fix that asks for a password waits for the person.
const TIMEOUT: Duration = Duration::from_secs(300);
/// The longest a button's text may be.
const BUTTON_MAX: usize = 28;
/// Programs a fix may not start with: shells and what deletes or runs as root. A command that
/// needs one of these is shown to be copied instead.
const NOT_RUN: &[&str] = &[
    "sh", "bash", "zsh", "fish", "dash", "env", "rm", "sudo", "doas", "su", "run0", "pkexec",
];

/// The parts of a code that act.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remedy {
    /// A service of the person's to start again: `uq-shell.service`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<String>,
    /// A program and its arguments. No shell reads it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run: Vec<String>,
    /// What the button says, in the person's words: "Restart the bar".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<String>,
    /// Asked before the fix runs. Needed when it can't be undone or something is lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// For a terminal, with a copy button: what needs root, or a name only the person knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// uqd says so in a notification when it is logged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub notify: bool,
    /// uqd runs the fix by itself, and speaks up only when that didn't help.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
}

impl Remedy {
    /// Whether there is something to push.
    pub fn runs(&self) -> bool {
        self.restart.is_some() || !self.run.is_empty()
    }

    /// What the button says.
    pub fn label(&self) -> &str {
        self.button.as_deref().unwrap_or("Fix")
    }

    /// Whether a list may say this.
    pub fn check(&self) -> Result<(), String> {
        if self.restart.is_some() && !self.run.is_empty() {
            return Err("has both `restart` and `run`: one button does one thing".into());
        }
        if let Some(u) = &self.restart
            && !services::is_service(u)
        {
            return Err(format!("restart: {u:?} isn't a service"));
        }
        if let Some(p) = self.run.first()
            && (p.is_empty() || p.contains('/') || p.starts_with('-'))
        {
            return Err(format!("run: {p:?} isn't a program's name"));
        }
        if let Some(p) = self.run.first()
            && NOT_RUN.contains(&p.as_str())
        {
            return Err(format!(
                "run: {p} may not be run by a button; put it in `command`, to be copied"
            ));
        }
        if self.button.is_none() && self.runs() {
            return Err("runs a fix without a `button` that says what it does".into());
        }
        if !self.runs() && (self.button.is_some() || self.ask.is_some() || self.auto) {
            return Err("`button`, `ask` and `auto` need `restart` or `run`".into());
        }
        if self.auto && self.ask.is_some() {
            return Err("`auto` can't be asked about first".into());
        }
        if let Some(b) = &self.button
            && (b.trim().is_empty() || b.chars().count() > BUTTON_MAX)
        {
            return Err(format!("button: {b:?} should be 1 to {BUTTON_MAX} letters"));
        }
        for (k, v) in [("ask", &self.ask), ("command", &self.command)] {
            if let Some(v) = v
                && (v.trim().is_empty() || v.contains('\n'))
            {
                return Err(format!("{k} should be one line"));
            }
        }
        Ok(())
    }

    /// Do it. The error is for a person.
    pub fn apply(&self) -> Result<(), String> {
        self.check()?;
        if let Some(u) = &self.restart {
            return services::start_again(u, false);
        }
        match self.run.split_first() {
            Some((program, args)) => run(program, args, TIMEOUT),
            None => Err("there is nothing to run for this one".into()),
        }
    }
}

/// Whether a problem comes with something to push, copy or open, or its words say that nothing
/// needs doing or ask for a report (which its card has a button for).
pub fn leads_somewhere(c: &Code) -> bool {
    let r = &c.remedy;
    let words = c.fix.to_lowercase();
    c.severity < Severity::Warn
        || c.retired
        || r.runs()
        || r.command.is_some()
        || c.page.is_some()
        || ["report", "nothing", "by itself", "on its own"]
            .iter()
            .any(|w| words.contains(w))
}

/// Run a program to its end; what it said last when it failed.
fn run(program: &str, args: &[String], timeout: Duration) -> Result<(), String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => format!("{program} isn't installed"),
            _ => format!("{program} couldn't be started: {e}"),
        })?;
    let said = child.stderr.take().map(|mut e| {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = e.read_to_end(&mut out);
            String::from_utf8_lossy(&out).into_owned()
        })
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{program} took too long, so it was stopped"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(format!("{program}: {e}")),
        }
    };
    if status.success() {
        return Ok(());
    }
    let said = said.and_then(|t| t.join().ok()).unwrap_or_default();
    Err(
        match said.lines().rev().map(str::trim).find(|l| !l.is_empty()) {
            Some(l) => l.chars().take(300).collect(),
            None => format!("{program} failed ({status})"),
        },
    )
}

/// Put text on the clipboard with `wl-copy`, which keeps serving the text after it returns.
pub fn copy(text: &str) -> Result<(), String> {
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                "copying needs wl-clipboard, which isn't installed".to_string()
            } else {
                format!("couldn't start wl-copy: {e}")
            }
        })?;
    child
        .stdin
        .take()
        .ok_or("wl-copy has no input")?
        .write_all(text.as_bytes())
        .map_err(|e| format!("couldn't copy: {e}"))?;
    match child.wait() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("wl-copy failed ({s})")),
        Err(e) => Err(format!("wl-copy failed: {e}")),
    }
}

/// When each code was last fixed, in seconds since the epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fixed {
    #[serde(default)]
    at: BTreeMap<String, i64>,
}

impl Fixed {
    fn path(state_dir: &Path) -> PathBuf {
        state_dir.join("problems-fixed.json")
    }

    /// Nothing was fixed when there is no file or it can't be read.
    pub fn load(state_dir: &Path) -> Fixed {
        std::fs::read_to_string(Self::path(state_dir))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Whether `code`, last logged at `time`, has been fixed since.
    pub fn since(&self, code: &str, time: i64) -> bool {
        self.at.get(code).is_some_and(|t| *t >= time)
    }

    /// Remember that `code` was fixed at `now`.
    pub fn set(state_dir: &Path, code: &str, now: i64) -> std::io::Result<()> {
        let mut f = Self::load(state_dir);
        f.at.insert(code.to_string(), now);
        std::fs::create_dir_all(state_dir)?;
        let text = serde_json::to_string_pretty(&f).map_err(std::io::Error::other)?;
        crate::atomic::atomic_write(&Self::path(state_dir), &text).map_err(std::io::Error::other)
    }
}

/// Fix `code` and remember it.
pub fn fix(code: &Code, state_dir: &Path) -> Result<(), String> {
    code.remedy.apply()?;
    if let Err(e) = Fixed::set(state_dir, &code.id, crate::clock::now_secs()) {
        tracing::debug!("remembering that {} was fixed: {e}", code.id);
    }
    Ok(())
}

#[cfg(test)]
#[path = "fix_tests.rs"]
mod tests;
