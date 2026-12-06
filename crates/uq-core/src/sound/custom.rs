//! The `uq-custom` sound theme uqd writes into `$XDG_DATA_HOME/sounds`: it inherits the chosen
//! pack and links the sounds chosen by hand, so GTK, Qt and Electron apps (libcanberra) hear the
//! same choices uQ plays. A group or event turned off links to a silent file.

use std::path::{Path, PathBuf};

use super::events::EVENTS;
use super::pack_theme;
use super::settings::{Choice, SoundSettings};
use super::theme::{CUSTOM_THEME, FALLBACK_THEME, Themes, is_sound_file};
use crate::paths::StartupPaths;

/// The silent sound the `uq` pack ships, linked for events that are off.
pub const SILENCE: &str = "uq-silence";

/// What `uq-custom/stereo` should hold: (event name, file it links to).
pub fn custom_theme_files(s: &SoundSettings, themes: &Themes) -> Vec<(String, PathBuf)> {
    let silence = themes.file_in("uq", SILENCE);
    let mut out = Vec::new();
    for e in EVENTS {
        let target = if !s.group_on(e.group) {
            silence.clone()
        } else {
            match s.events.get(e.name).and_then(|c| Choice::parse(c)) {
                Some(Choice::None) => silence.clone(),
                Some(Choice::File(p)) => Some(PathBuf::from(p)).filter(|p| is_sound_file(p)),
                Some(Choice::FromPack(id)) => {
                    pack_theme(&id).and_then(|t| themes.lookup(t, e.name))
                }
                // An event that is off unless chosen: silent for apps too.
                None if !e.default_on => silence.clone(),
                Some(Choice::Pack) | None => None,
            }
        };
        if let Some(t) = target {
            out.push((e.name.to_string(), t));
        }
    }
    out
}

fn index_theme(s: &SoundSettings) -> String {
    let inherits = match pack_theme(&s.pack) {
        Some(t) if t != FALLBACK_THEME && t != CUSTOM_THEME => format!("{t},{FALLBACK_THEME}"),
        _ => FALLBACK_THEME.to_string(),
    };
    format!(
        "# Written by uQ from Settings › Sound › Sounds. Changes here are replaced.\n\
         [Sound Theme]\nName=uQ (your choices)\nComment=The chosen pack with the sounds picked \
         in Settings\nInherits={inherits}\nDirectories=stereo\n\n[stereo]\nOutputProfile=stereo\n"
    )
}

/// Write `uq-custom` under the user's data folder: `index.theme`, and in `stereo/` one link per
/// hand-picked or silenced event. Links from an earlier write that are no longer wanted go;
/// files that aren't links are left alone.
pub fn write_custom_theme(paths: &StartupPaths, s: &SoundSettings) -> std::io::Result<PathBuf> {
    let themes = Themes::from_paths(paths);
    let dir = paths.data_home.join("sounds").join(CUSTOM_THEME);
    let stereo = dir.join("stereo");
    std::fs::create_dir_all(&stereo)?;
    crate::atomic::atomic_write(&dir.join("index.theme"), &index_theme(s))?;
    let wanted = custom_theme_files(s, &themes);
    for entry in std::fs::read_dir(&stereo)?.flatten() {
        let p = entry.path();
        if p.symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            std::fs::remove_file(&p)?;
        }
    }
    for (name, target) in wanted {
        let ext = target.extension().and_then(|e| e.to_str()).unwrap_or("oga");
        let link = stereo.join(format!("{name}.{}", ext.to_ascii_lowercase()));
        if link.exists() {
            continue;
        }
        link_to(&target, &link)?;
    }
    Ok(dir)
}

fn link_to(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}
