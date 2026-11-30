//! Is the focused window a game? While one is, the controller is the game's and uqpad stands
//! back, so a button never acts twice.
//!
//! Three signs, any one is enough: the window's class is a known kind of game (a Steam game,
//! gamescope, Big Picture, an emulator, a Windows program under Wine); the owner listed it; or
//! the window's own program has a controller open.

use crate::config::Config;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Window {
    pub class: String,
    pub title: String,
    pub pid: i32,
}

/// Emulators and game front ends that take the whole controller, by window class (lower case).
const GAME_CLASSES: &[&str] = &[
    "gamescope",
    "retroarch",
    "org.libretro.retroarch",
    "emulationstation",
    "es-de",
    "org.es_de.frontend",
    "dolphin-emu",
    "org.dolphinemu.dolphin-emu",
    "pcsx2-qt",
    "net.pcsx2.pcsx2",
    "rpcs3",
    "net.rpcs3.rpcs3",
    "duckstation-qt",
    "org.duckstation.duckstation",
    "ppsspp",
    "org.ppsspp.ppsspp",
    "ppssppsdl",
    "ppssppqt",
    "cemu",
    "info.cemu.cemu",
    "xemu",
    "app.xemu.xemu",
    "mgba",
    "io.mgba.mgba",
    "melonds",
    "net.kuribo64.melonds",
    "ryujinx",
    "org.ryujinx.ryujinx",
    "eden",
    "azahar",
    "org.azahar_emu.azahar",
    "moonlight",
    "com.moonlight_stream.moonlight",
    "chiaki",
    "io.github.streetpea.chiaki-ng",
    "xonotic-sdl",
    "supertuxkart",
];

/// Programs that keep every controller open without playing with it.
const NOT_GAMES: &[&str] = &["steam", "steamwebhelper", "uq-settings"];

fn listed(list: &[String], class: &str) -> bool {
    list.iter().any(|c| c.eq_ignore_ascii_case(class))
}

/// `holds_pad`: the window's program (or one it started) has a controller open.
pub fn is_game(w: &Window, cfg: &Config, holds_pad: bool) -> bool {
    let class = w.class.to_ascii_lowercase();
    if listed(&cfg.not_games, &class) {
        return false;
    }
    if listed(&cfg.games, &class) {
        return true;
    }
    if class == "steam" {
        return w.title.contains("Big Picture");
    }
    if class.starts_with("steam_app_")
        || class.ends_with(".exe")
        || GAME_CLASSES.contains(&class.as_str())
    {
        return true;
    }
    holds_pad && !NOT_GAMES.contains(&class.as_str())
}

/// The parent of process `pid`, from /proc/PID/stat.
fn parent(proc_dir: &Path, pid: i32) -> Option<i32> {
    let stat = std::fs::read_to_string(proc_dir.join(pid.to_string()).join("stat")).ok()?;
    // The name (field 2) is in brackets and may hold spaces and brackets: read after the last ")".
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn has_pad_open(proc_dir: &Path, pid: i32) -> bool {
    let Ok(fds) = std::fs::read_dir(proc_dir.join(pid.to_string()).join("fd")) else {
        return false;
    };
    fds.flatten().any(|fd| {
        std::fs::read_link(fd.path()).is_ok_and(|to| {
            let to = to.to_string_lossy();
            to.starts_with("/dev/input/js") || to.starts_with("/dev/input/event")
        })
    })
}

/// Whether `pid` or a process it started (to any depth) has an input device open. Only the
/// user's own processes can be read, which is all a window can belong to. `me` (uqpad itself,
/// which has every pad open) never counts.
pub fn holds_pad(proc_dir: &Path, pid: i32, me: i32) -> bool {
    if pid <= 1 {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(proc_dir) else {
        return false;
    };
    let pids: Vec<i32> = entries
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    pids.into_iter().filter(|p| *p != me).any(|p| {
        // Walk up from p: is `pid` p itself or one of its ancestors?
        let mut at = p;
        for _ in 0..32 {
            if at == pid {
                return has_pad_open(proc_dir, p);
            }
            match parent(proc_dir, at) {
                Some(up) if up > 1 => at = up,
                _ => break,
            }
        }
        false
    })
}
