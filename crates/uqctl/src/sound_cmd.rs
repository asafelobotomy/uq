//! `uqctl sound`: play an event sound as Settings › Sound › Sounds says (`play`), print the file
//! it would play (`file`), or list the packs, groups and events (`list`). Reads the saved settings
//! straight from `state.toml`, so it works without uqd and costs no bus round trip; the shell's
//! bridge plays through the same [`play_event`].

use clap::Subcommand;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;
use uq_core::paths::Paths;
use uq_core::sound::{self, Group, SoundSettings, Themes};

#[derive(Subcommand)]
pub(crate) enum SoundCmd {
    /// Play the sound for an event name (`message-new-instant`, `screen-capture`). Silent when
    /// event sounds, the event's group or the event itself are off.
    Play {
        name: String,
        /// Play this pack's sound, whatever is switched on (what Settings' play buttons do).
        #[arg(long, value_name = "PACK")]
        preview: Option<String>,
    },
    /// Print the file the event would play now; exit 1 when it is silent.
    File { name: String },
    /// The packs, groups and events, with what each plays now.
    List {
        #[arg(long)]
        json: bool,
    },
}

/// The saved sound settings, or the defaults. Never renames a broken file (uqd does that).
pub(crate) fn settings(paths: &Paths) -> SoundSettings {
    std::fs::read_to_string(&paths.state_file)
        .ok()
        .and_then(|src| uq_core::state::State::parse_strict(&src).ok())
        .map(|st| st.settings.sounds)
        .unwrap_or_default()
}

/// Play `name` as the settings say. `Ok(None)` when it is silent.
pub(crate) fn play_event(paths: &Paths, name: &str) -> Result<Option<PathBuf>, String> {
    if !sound::valid_sound_name(name) {
        return Err(format!("{name:?} isn't a sound name"));
    }
    let s = settings(paths);
    let Some(file) = sound::resolve(&s, &Themes::from_paths(&paths.startup), name) else {
        return Ok(None);
    };
    sound::play_file(&file, s.volume).map_err(|e| format!("[SOUND-002] {e}"))?;
    Ok(Some(file))
}

fn list(paths: &Paths) -> Value {
    let s = settings(paths);
    let themes = Themes::from_paths(&paths.startup);
    let packs: Vec<Value> = sound::PACKS
        .iter()
        .map(|p| {
            let installed = p.theme.is_empty() || themes.has(p.theme);
            json!({"id": p.id, "label": p.label, "blurb": p.blurb, "installed": installed})
        })
        .collect();
    let groups: Vec<Value> = Group::ALL
        .iter()
        .map(|g| json!({"id": g.id(), "label": g.label(), "on": s.group_on(*g)}))
        .collect();
    let events: Vec<Value> = sound::EVENTS
        .iter()
        .map(|e| {
            json!({
                "name": e.name,
                "label": e.label,
                "group": e.group.id(),
                "choice": s.events.get(e.name).cloned()
                    .unwrap_or_else(|| (if e.default_on { "pack" } else { "none" }).into()),
                "file": sound::resolve(&s, &themes, e.name).map(|p| p.display().to_string()),
            })
        })
        .collect();
    json!({
        "enabled": s.enabled, "pack": s.pack, "volume": s.volume,
        "packs": packs, "groups": groups, "events": events,
        "themes": themes.installed(),
    })
}

pub(crate) fn main(cmd: SoundCmd) -> ExitCode {
    let paths = Paths::from_env();
    match cmd {
        SoundCmd::Play {
            name,
            preview: None,
        } => match play_event(&paths, &name) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("uqctl: {e}");
                ExitCode::FAILURE
            }
        },
        SoundCmd::Play {
            name,
            preview: Some(pack),
        } => {
            let themes = Themes::from_paths(&paths.startup);
            let Some(file) = sound::preview(&themes, &pack, &name) else {
                return ExitCode::FAILURE;
            };
            match sound::play_file(&file, settings(&paths).volume) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("uqctl: [SOUND-002] {e}");
                    ExitCode::FAILURE
                }
            }
        }
        SoundCmd::File { name } => {
            let s = settings(&paths);
            match sound::resolve(&s, &Themes::from_paths(&paths.startup), &name) {
                Some(f) => {
                    println!("{}", f.display());
                    ExitCode::SUCCESS
                }
                None => ExitCode::FAILURE,
            }
        }
        SoundCmd::List { json: true } => {
            println!("{}", list(&paths));
            ExitCode::SUCCESS
        }
        SoundCmd::List { json: false } => {
            let v = list(&paths);
            let on = if v["enabled"] == true { "on" } else { "off" };
            println!(
                "Event sounds: {on}, pack {}, volume {}%",
                v["pack"].as_str().unwrap_or(""),
                v["volume"]
            );
            for g in v["groups"].as_array().into_iter().flatten() {
                let state = if g["on"] == true { "on" } else { "off" };
                println!("\n{} ({state})", g["label"].as_str().unwrap_or(""));
                for e in v["events"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|e| e["group"] == g["id"])
                {
                    let file = e["file"].as_str().unwrap_or("silent");
                    println!("  {:<34} {}", e["name"].as_str().unwrap_or(""), file);
                }
            }
            ExitCode::SUCCESS
        }
    }
}
