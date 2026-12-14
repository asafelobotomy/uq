//! `uqctl pad` and `uqctl osk`: talk to `uqpad` (game controllers) and the shell's on-screen
//! keyboard.

use crate::pad_radial::{self, RadialCmd};
use clap::Subcommand;
use std::process::{Command, ExitCode};
use uqpad::clients::call;
use uqpad::config::{Config, Confirm, OskAuto, config_path, socket_path};
use uqpad::ipc::Request;

#[derive(Subcommand)]
pub enum PadCmd {
    /// Connected controllers, and whether they are driving the desktop.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Stop driving the desktop from the controller until `resume`.
    Pause,
    Resume,
    /// What each button does.
    Buttons,
    /// Show the settings, or change one (`uqctl pad config set pointer_speed 1.5`).
    Config {
        #[command(subcommand)]
        cmd: Option<ConfigCmd>,
    },
    /// Make uqpad read its settings file again.
    Reload,
    /// uqRadial, the ring of shortcuts the left stick's click opens: list it or change it.
    Radial {
        #[command(subcommand)]
        cmd: RadialCmd,
    },
}

#[derive(Subcommand)]
pub enum ConfigCmd {
    /// enabled, pause_in_games (true/false); pointer_speed, scroll_speed (0.2 to 4);
    /// deadzone (0.02 to 0.6); confirm (auto, south, east).
    Set {
        key: String,
        value: String,
    },
    /// Always treat a window class as a game (the controller is left to it).
    GameAdd {
        class: String,
    },
    GameRemove {
        class: String,
    },
    /// Never treat a window class as a game.
    NotGameAdd {
        class: String,
    },
    NotGameRemove {
        class: String,
    },
}

#[derive(Subcommand)]
pub enum OskCmd {
    /// Show the on-screen keyboard.
    Show,
    Hide,
    Toggle,
}

const BUTTONS: &str = "\
On the desktop
  D-pad               arrow keys
  A / B               Enter / Escape   (swapped on Nintendo pads; see `confirm`)
  X                   on-screen keyboard
  Y                   look=see>do_
  L1 / R1             previous / next field (Shift+Tab / Tab)
  Right stick         pointer
  R2 / L2             click / right click (hold R2 to drag)
  Right stick click   middle click
  Left stick          scroll
  Left stick click    uqRadial, the ring of shortcuts: hold it, point a stick at one and
                      let go; or tap it, aim with a stick, the d-pad or L1/R1, A runs, B closes
  Start               app menu
  Select (tap)        walk the bar: left and right step along it, A clicks, X opens its menu,
                      up and down turn the wheel on it, B leaves
  In a popup          the d-pad steps over what is in it, A clicks, B closes;
                      left and right change a slider

Hold Select
  D-pad               focus the window on that side
  Left stick          move the window that way
  A / B               maximise / close the window
  X / Y               float the window / next layout
  L1 / R1             previous / next workspace
  L2 / R2             send the window to the previous / next workspace
  Start               power menu
  Stick clicks        left: notifications, right: quick settings

With the on-screen keyboard up
  D-pad, left stick   move over the keys
  A                   type the key        B        close the keyboard
  X                   Backspace           Y        Space
  L2 (hold)           Shift               Start    Enter
  L1 / R1             move the text cursor
  Right stick click   letters / signs

Anywhere
  Both stick clicks, held   pause or resume controller control
";

fn truth(v: &str, key: &str) -> Result<bool, String> {
    match v {
        "true" | "on" | "yes" => Ok(true),
        "false" | "off" | "no" => Ok(false),
        _ => Err(format!("{key} must be true or false")),
    }
}

fn within(v: &str, lo: f32, hi: f32, key: &str) -> Result<f32, String> {
    v.parse::<f32>()
        .ok()
        .filter(|n| (lo..=hi).contains(n))
        .ok_or_else(|| format!("{key} must be a number from {lo} to {hi}"))
}

fn class_of(class: &str) -> Result<String, String> {
    let c = class.trim();
    if c.is_empty() || c.len() > 128 {
        return Err("the window class must be 1 to 128 characters".into());
    }
    Ok(c.to_string())
}

fn add(list: &mut Vec<String>, class: &str) -> Result<(), String> {
    let c = class_of(class)?;
    if !list.iter().any(|a| a.eq_ignore_ascii_case(&c)) {
        list.push(c);
    }
    Ok(())
}

/// Apply one change to the settings. Pure, so the rules are tested without a file.
pub fn apply(cfg: &mut Config, cmd: &ConfigCmd) -> Result<(), String> {
    match cmd {
        ConfigCmd::Set { key, value } => match key.as_str() {
            "enabled" => cfg.enabled = truth(value, key)?,
            "pause_in_games" => cfg.pause_in_games = truth(value, key)?,
            "pointer_speed" => cfg.pointer_speed = within(value, 0.2, 4.0, key)?,
            "scroll_speed" => cfg.scroll_speed = within(value, 0.2, 4.0, key)?,
            "deadzone" => cfg.deadzone = within(value, 0.02, 0.6, key)?,
            "confirm" => {
                cfg.confirm = match value.as_str() {
                    "auto" => Confirm::Auto,
                    "south" => Confirm::South,
                    "east" => Confirm::East,
                    _ => return Err("confirm must be auto, south or east".into()),
                }
            }
            "osk_auto" => {
                cfg.osk_auto = match value.as_str() {
                    "off" => OskAuto::Off,
                    "pad" => OskAuto::Pad,
                    "always" => OskAuto::Always,
                    _ => return Err("osk_auto must be off, pad or always".into()),
                }
            }
            other => return Err(format!("unknown setting {other}")),
        },
        ConfigCmd::GameAdd { class } => add(&mut cfg.games, class)?,
        ConfigCmd::GameRemove { class } => {
            cfg.games.retain(|a| !a.eq_ignore_ascii_case(class.trim()))
        }
        ConfigCmd::NotGameAdd { class } => add(&mut cfg.not_games, class)?,
        ConfigCmd::NotGameRemove { class } => cfg
            .not_games
            .retain(|a| !a.eq_ignore_ascii_case(class.trim())),
    }
    Ok(())
}

fn save(cfg: &Config) -> Result<(), String> {
    let path = config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn ok(req: Request) -> Result<serde_json::Value, String> {
    let reply = call(&socket_path(), &req)?;
    if reply["ok"] == true {
        Ok(reply)
    } else {
        Err(reply["error"]
            .as_str()
            .unwrap_or("uqpad refused")
            .to_string())
    }
}

/// The status as people read it.
pub fn describe(s: &serde_json::Value) -> String {
    let pads: Vec<&str> = s["pads"].as_array().map_or(Vec::new(), |a| {
        a.iter().filter_map(|p| p.as_str()).collect()
    });
    let mut out = if pads.is_empty() {
        "No controller connected.\n".to_string()
    } else {
        format!("Controllers: {}\n", pads.join(", "))
    };
    out.push_str(match (s["paused"] == true, s["why"].as_str()) {
        (false, _) => "Driving the desktop.",
        (true, Some("off")) => {
            "Controller control is switched off (uqctl pad config set enabled true)."
        }
        (true, Some("game")) => "Left to the game that has focus.",
        (true, _) => "Paused (uqctl pad resume).",
    });
    if let Some(g) = s["game"].as_str() {
        out.push_str(&format!("\nGame: {g}"));
    }
    out
}

fn run(cmd: PadCmd) -> Result<(), String> {
    match cmd {
        PadCmd::Status { json } => {
            let s = ok(Request::Status)?;
            println!("{}", if json { s.to_string() } else { describe(&s) });
        }
        PadCmd::Pause => drop(ok(Request::Pause { paused: true })?),
        PadCmd::Resume => drop(ok(Request::Pause { paused: false })?),
        PadCmd::Buttons => print!("{BUTTONS}"),
        PadCmd::Reload => drop(ok(Request::Reload)?),
        PadCmd::Config { cmd: None } => {
            // JSON, as the Settings page reads it.
            let cfg = Config::load(&config_path());
            println!(
                "{}",
                serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?
            );
        }
        PadCmd::Config { cmd: Some(cmd) } => {
            let mut cfg = Config::load(&config_path());
            apply(&mut cfg, &cmd)?;
            save(&cfg)?;
            // Not running is fine: it reads the file when it starts.
            let _ = call(&socket_path(), &Request::Reload);
        }
        PadCmd::Radial {
            cmd: RadialCmd::List { json },
        } => {
            let cfg = Config::load(&config_path());
            if json {
                println!("{}", pad_radial::listing(&cfg, &pad_radial::apps()));
            } else {
                print!("{}", pad_radial::describe(&cfg));
            }
        }
        PadCmd::Radial { cmd } => {
            let mut cfg = Config::load(&config_path());
            pad_radial::apply(&mut cfg, &cmd)?;
            save(&cfg)?;
            let _ = call(&socket_path(), &Request::Reload);
        }
    }
    Ok(())
}

pub fn main(cmd: PadCmd) -> ExitCode {
    match run(cmd) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("uqctl pad: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The on-screen keyboard is the shell's: ask it over its IPC.
pub fn osk(cmd: OskCmd) -> ExitCode {
    let verb = match cmd {
        OskCmd::Show => "show",
        OskCmd::Hide => "hide",
        OskCmd::Toggle => "toggle",
    };
    let shell = std::env::var("UQ_SHELL_DIR").unwrap_or_else(|_| "/usr/share/uq/shell".into());
    let done = Command::new("qs")
        .args(["ipc", "-p", &shell, "call", "osk", verb])
        .output();
    match done {
        Ok(o) if o.status.success() => ExitCode::SUCCESS,
        Ok(o) => {
            eprintln!(
                "uqctl osk: the shell didn't answer ({})",
                String::from_utf8_lossy(&o.stderr).trim()
            );
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("uqctl osk: couldn't run qs: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(cfg: &mut Config, key: &str, value: &str) -> Result<(), String> {
        apply(
            cfg,
            &ConfigCmd::Set {
                key: key.into(),
                value: value.into(),
            },
        )
    }

    #[test]
    fn settings_are_checked_before_they_are_saved() {
        let mut cfg = Config::default();
        set(&mut cfg, "pointer_speed", "1.5").unwrap();
        set(&mut cfg, "confirm", "east").unwrap();
        set(&mut cfg, "enabled", "off").unwrap();
        set(&mut cfg, "osk_auto", "always").unwrap();
        assert_eq!(cfg.osk_auto, OskAuto::Always);
        assert!(set(&mut cfg, "osk_auto", "sometimes").is_err());
        assert_eq!(
            (cfg.pointer_speed, cfg.confirm, cfg.enabled),
            (1.5, Confirm::East, false)
        );
        assert!(set(&mut cfg, "pointer_speed", "40").is_err());
        assert!(set(&mut cfg, "deadzone", "none").is_err());
        assert!(set(&mut cfg, "confirm", "north").is_err());
        assert!(set(&mut cfg, "colour", "red").is_err());
        assert_eq!(cfg.pointer_speed, 1.5, "a refused value changes nothing");
    }

    #[test]
    fn the_game_lists_hold_each_class_once() {
        let mut cfg = Config::default();
        apply(
            &mut cfg,
            &ConfigCmd::GameAdd {
                class: " MyGame ".into(),
            },
        )
        .unwrap();
        apply(
            &mut cfg,
            &ConfigCmd::GameAdd {
                class: "mygame".into(),
            },
        )
        .unwrap();
        assert_eq!(cfg.games, ["MyGame"]);
        apply(
            &mut cfg,
            &ConfigCmd::GameRemove {
                class: "MYGAME".into(),
            },
        )
        .unwrap();
        assert!(cfg.games.is_empty());
        assert!(apply(&mut cfg, &ConfigCmd::NotGameAdd { class: "  ".into() }).is_err());
    }

    #[test]
    fn status_reads_as_a_sentence() {
        let s = serde_json::json!({"pads": ["Xbox Wireless Controller"], "paused": true, "why": "game", "game": "steam_app_620"});
        let text = describe(&s);
        assert!(
            text.contains("Xbox Wireless Controller")
                && text.contains("Left to the game")
                && text.contains("steam_app_620"),
            "{text}"
        );
        assert!(
            describe(&serde_json::json!({"pads": [], "paused": false}))
                .starts_with("No controller connected.")
        );
    }
}
