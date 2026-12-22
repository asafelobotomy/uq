//! `uqctl brightness screens` and `uqctl brightness --screen NAME …`: the brightness of desktop
//! monitors, through ddcutil (uq_core::ddc). Only monitors chosen in Settings › Displays are read
//! or written; for the others, `screens` says only that they are there.
//!
//! The settings are read from state.toml, so this works without uqd.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Value, json};
use uq_core::backlight::{self, Change};
use uq_core::ddc::{self, Screen};
use uq_core::paths::Paths;
use uq_core::state::State;

/// Finding the monitors asks each one in turn; a sleeping one is slow to give up on.
const DETECT: Duration = Duration::from_secs(20);
const ANSWER: Duration = Duration::from_secs(5);

pub struct Tool {
    program: PathBuf,
    /// The ids of the monitors uQ may change.
    allowed: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum Failure {
    /// ddcutil isn't installed.
    Missing,
    Said(String),
}

impl Failure {
    fn text(&self) -> String {
        match self {
            Failure::Missing => "ddcutil isn't installed; it changes a monitor's brightness".into(),
            Failure::Said(s) => s.clone(),
        }
    }
}

impl Tool {
    pub fn system() -> Self {
        let state = State::load(&Paths::from_env().state_file);
        Self {
            program: "ddcutil".into(),
            allowed: state.settings.brightness.screens,
        }
    }

    async fn run(&self, args: &[&str], limit: Duration) -> Result<String, Failure> {
        let out = tokio::process::Command::new(&self.program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .kill_on_drop(true)
            .output();
        let out = match tokio::time::timeout(limit, out).await {
            Err(_) => return Err(Failure::Said("the monitor didn't answer".into())),
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => return Err(Failure::Missing),
            Ok(Err(e)) => return Err(Failure::Said(format!("ddcutil didn't start: {e}"))),
            Ok(Ok(out)) => out,
        };
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let said = String::from_utf8_lossy(&out.stderr);
        let first = said.lines().find(|l| !l.trim().is_empty());
        let first = uq_core::settings::clean_text(first.unwrap_or("ddcutil failed"), 200);
        Err(Failure::Said(first))
    }

    async fn detect(&self) -> Result<Vec<Screen>, Failure> {
        match self.run(&["detect", "--terse"], DETECT).await {
            // It fails when no monitor answers, or without the i2c devices: none either way.
            Err(Failure::Said(_)) => Ok(Vec::new()),
            other => Ok(ddc::parse_detect(&other?)),
        }
    }

    async fn level(&self, bus: u32) -> Result<(u32, u32), Failure> {
        let bus = bus.to_string();
        let args = ["getvcp", ddc::BRIGHTNESS, "--terse", "--bus", &bus];
        let text = self.run(&args, ANSWER).await?;
        ddc::parse_level(&text)
            .ok_or_else(|| Failure::Said("the monitor doesn't say how bright it is".into()))
    }

    /// `{tool, screens: [{id, label, output, bus, on, percent}]}`; `tool` is false without
    /// ddcutil. `percent` is null for a monitor that isn't on or doesn't say.
    pub async fn list(&self) -> Value {
        let found = match self.detect().await {
            Ok(f) => f,
            Err(_) => return json!({"tool": false, "screens": []}),
        };
        let mut screens = Vec::new();
        for s in found {
            let on = self.allowed.contains(&s.id);
            let percent = if on {
                let level = self.level(s.bus).await.ok();
                level.map(|(current, max)| ddc::percent(current, max))
            } else {
                None
            };
            screens.push(json!({"id": s.id, "label": s.label(), "output": s.output,
                "bus": s.bus, "on": on, "percent": percent}));
        }
        json!({"tool": true, "screens": screens})
    }

    /// Change the monitor called `name` (its id, model or connector); the new percent.
    pub async fn change(
        &self,
        name: &str,
        bus: Option<u32>,
        change: Change,
    ) -> Result<u32, Failure> {
        let (id, bus) = match bus {
            // The shell knows the bus from `screens`, which saves looking for it again.
            Some(bus) => (name.to_string(), bus),
            None => {
                let all = self.detect().await?;
                let hit = all.into_iter().find(|s| {
                    s.id == name || s.label() == name || s.output.as_deref() == Some(name)
                });
                let s = hit.ok_or_else(|| {
                    Failure::Said(format!("no monitor called {name} takes commands"))
                })?;
                (s.id, s.bus)
            }
        };
        if !self.allowed.contains(&id) {
            return Err(Failure::Said(format!(
                "turn {name} on in Settings › Displays › Brightness first"
            )));
        }
        let (current, max) = self.level(bus).await?;
        let now = f64::from(ddc::percent(current, max));
        let to = match change {
            Change::Set(p) => p,
            Change::Step(dir) => now + f64::from(dir) * backlight::STEP,
        };
        let to = to.clamp(0.0, 100.0).round() as u32;
        let raw = ddc::raw(to, max);
        if raw != current {
            let (raw, bus) = (raw.to_string(), bus.to_string());
            // Not read back: the reply is slow, and some monitors answer with the old value.
            let args = ["setvcp", ddc::BRIGHTNESS, &raw, "--noverify", "--bus", &bus];
            self.run(&args, ANSWER).await?;
        }
        Ok(to)
    }
}

pub async fn screens() -> ExitCode {
    println!("{}", Tool::system().list().await);
    ExitCode::SUCCESS
}

pub async fn main(name: &str, bus: Option<u32>, change: Option<String>) -> ExitCode {
    let Some(change) = change.as_deref().and_then(backlight::parse_change) else {
        eprintln!("uqctl brightness: use up, down or a percent such as 40%");
        return ExitCode::from(2);
    };
    match Tool::system().change(name, bus, change).await {
        Ok(percent) => {
            println!("{percent}%");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("uqctl brightness: {}", e.text());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ddcutil with one monitor on bus 5, whose level is in the file `level`; it notes what it
    /// was asked in `asked`. Written by another process, so nothing here holds it open.
    fn tool(dir: &std::path::Path, allowed: &[&str]) -> Tool {
        let script = r#"#!/bin/sh
d="$(dirname "$0")"; echo "$*" >>"$d/asked"
case "$1" in
detect) printf 'Display 1\n   I2C bus: /dev/i2c-5\n   DRM connector: card1-DP-1\n   Monitor: DEL:U2723QE:A1\n' ;;
getvcp) echo "VCP 10 C $(cat "$d/level") 200" ;;
setvcp) printf %s "$3" >"$d/level" ;;
esac
"#;
        let program = dir.join("ddcutil");
        std::fs::write(dir.join("level"), "100").unwrap();
        let ok = std::process::Command::new("sh")
            .args([
                "-c",
                r#"printf %s "$1" >"$2" && chmod +x "$2""#,
                "sh",
                script,
            ])
            .arg(&program)
            .status()
            .unwrap()
            .success();
        assert!(ok);
        Tool {
            program,
            allowed: allowed.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn asked(dir: &std::path::Path) -> String {
        std::fs::read_to_string(dir.join("asked")).unwrap_or_default()
    }

    #[tokio::test]
    async fn a_monitor_that_isnt_on_is_listed_and_never_touched() {
        let d = tempfile::tempdir().unwrap();
        let t = tool(d.path(), &[]);
        let v = t.list().await;
        assert_eq!(v["tool"], true);
        assert_eq!(v["screens"][0]["label"], "U2723QE");
        assert_eq!(v["screens"][0]["on"], false);
        assert_eq!(v["screens"][0]["percent"], Value::Null);
        for bus in [None, Some(5)] {
            let e = t.change("DEL:U2723QE:A1", bus, Change::Set(10.0)).await;
            assert!(e.unwrap_err().text().contains("Settings › Displays"));
        }
        assert!(!asked(d.path()).contains("vcp"));
    }

    #[tokio::test]
    async fn one_that_is_on_steps_and_sets_on_its_own_scale() {
        let d = tempfile::tempdir().unwrap();
        let t = tool(d.path(), &["DEL:U2723QE:A1"]);
        assert_eq!(t.list().await["screens"][0]["percent"], 50);
        assert_eq!(t.change("DP-1", None, Change::Step(1)).await, Ok(55));
        let id = "DEL:U2723QE:A1";
        assert_eq!(t.change(id, Some(5), Change::Set(30.0)).await, Ok(30));
        assert!(asked(d.path()).contains("setvcp 10 60 --noverify --bus 5"));
        let writes = asked(d.path()).matches("setvcp").count();
        assert_eq!(t.change(id, Some(5), Change::Set(30.0)).await, Ok(30));
        assert_eq!(
            asked(d.path()).matches("setvcp").count(),
            writes,
            "no change"
        );
        assert!(t.change("DP-9", None, Change::Step(1)).await.is_err());
    }

    #[tokio::test]
    async fn without_ddcutil_it_says_so() {
        let t = Tool {
            program: "/nonexistent/ddcutil".into(),
            allowed: vec!["a".into()],
        };
        assert_eq!(t.list().await, json!({"tool": false, "screens": []}));
        let e = t.change("a", Some(1), Change::Step(1)).await.unwrap_err();
        assert_eq!(e, Failure::Missing);
    }
}
