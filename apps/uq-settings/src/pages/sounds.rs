//! The logic behind Settings › Sound › Sounds: the event sound pack, its loudness, which groups
//! and events play, and the play buttons. [`SoundsState`] reads uqd's settings and writes the
//! `sounds.*` keys (`SetSetting`); a group or event change rewrites its whole map, under the
//! write lock, from what uqd holds now. Play buttons play here, never through uqd. Plain Rust,
//! tested against the fake uqd; `crate::sounds_model` is the thin QML object around it.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tokio::sync::Mutex;
use uq_core::client::DesktopProxy;
use uq_core::paths::Paths;
use uq_core::sound::{self, Choice, SOUND_KEYS, SoundSettings, Themes};

use crate::pages::runner::{ORIGIN, PageLogic, parse_json};

/// The noise filter Clear voice runs (package noise-suppression-for-voice).
const NOISE_FILTER: &str = "/usr/lib/ladspa/librnnoise_ladspa.so";

#[derive(Debug, Clone)]
pub enum Op {
    Refresh,
    /// `sounds.enabled`, `sounds.pack`, `sounds.volume` or `sounds.clear_voice`.
    SetSetting {
        key: String,
        value: Value,
    },
    /// One group on or off.
    SetGroup {
        id: String,
        on: bool,
    },
    /// One event's choice (`pack`, `none`, `pack:<id>`, `file:<path>`); "" goes back to its
    /// default.
    SetEvent {
        name: String,
        choice: String,
    },
    /// Every group and event back to its default.
    ResetChoices,
    /// Play a pack's sound for an event (the pack cards' play buttons).
    Preview {
        pack: String,
        name: String,
    },
    /// Play what an event plays now, even with its group off (the event rows' play buttons).
    PlayEvent {
        name: String,
    },
}

pub struct SoundsState {
    conn: zbus::Connection,
    write: Mutex<()>,
    /// Where sound themes are looked for; tests point it at their own folders.
    themes: Themes,
}

impl SoundsState {
    pub fn new(conn: zbus::Connection) -> Self {
        Self::with_themes(conn, Themes::from_paths(&Paths::from_env().startup))
    }

    pub fn with_themes(conn: zbus::Connection, themes: Themes) -> Self {
        Self {
            conn,
            write: Mutex::new(()),
            themes,
        }
    }

    async fn current(&self, proxy: &DesktopProxy<'_>) -> zbus::Result<SoundSettings> {
        let all = parse_json(&proxy.get_settings().await?)?;
        Ok(serde_json::from_value(all["sounds"].clone()).unwrap_or_default())
    }

    fn play(&self, file: Option<PathBuf>, volume: u8) -> zbus::Result<()> {
        let Some(file) = file else {
            return Err(zbus::Error::Failure("this one plays no sound".into()));
        };
        sound::play_file(&file, volume)
            .map_err(|e| zbus::Error::Failure(format!("[SOUND-002] {e}")))
    }
}

/// What an event plays when it is heard, whatever its group and the master switch say.
fn heard(s: &SoundSettings, themes: &Themes, name: &str) -> Option<PathBuf> {
    let mut s = s.clone();
    s.enabled = true;
    if let Some(e) = sound::event(name) {
        s.groups.insert(e.group.id().into(), true);
    }
    sound::resolve(&s, themes, name)
}

/// A file chosen in the file dialog: a `file://` URL or a path.
pub fn choice_for_file(url: &str) -> Option<String> {
    let path = url.strip_prefix("file://").unwrap_or(url);
    let path = percent_decode(path);
    (sound::valid_sound_file(&path) && Path::new(&path).is_file()).then(|| format!("file:{path}"))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Some(v) = std::str::from_utf8(&b[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl PageLogic for SoundsState {
    type Op = Op;

    fn refresh() -> Op {
        Op::Refresh
    }

    fn is_refresh(op: &Op) -> bool {
        matches!(op, Op::Refresh)
    }

    fn write_lock(&self) -> &Mutex<()> {
        &self.write
    }

    async fn apply(&self, op: Op) -> zbus::Result<()> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        let (key, value) = match op {
            Op::Refresh => return Ok(()),
            Op::SetSetting { key, value } => {
                if !SOUND_KEYS[..4].contains(&key.as_str()) {
                    return Err(zbus::Error::Failure(format!("unknown setting {key:?}")));
                }
                (key, value)
            }
            Op::SetGroup { id, on } => {
                let s = self.current(&proxy).await?;
                let mut groups: serde_json::Map<String, Value> = sound::Group::ALL
                    .iter()
                    .map(|g| (g.id().to_string(), json!(s.group_on(*g))))
                    .collect();
                groups.insert(id, json!(on));
                ("sounds.groups".into(), Value::Object(groups))
            }
            Op::SetEvent { name, choice } => {
                let mut events = self.current(&proxy).await?.events;
                let default =
                    sound::event(&name).map(|e| if e.default_on { "pack" } else { "none" });
                if choice.is_empty() || Some(choice.as_str()) == default {
                    events.remove(&name);
                } else if Choice::parse(&choice).is_some() {
                    events.insert(name, choice);
                } else {
                    return Err(zbus::Error::Failure(format!(
                        "{choice:?} isn't a sound choice"
                    )));
                }
                ("sounds.events".into(), json!(events))
            }
            Op::ResetChoices => {
                proxy.set_setting("sounds.groups", "{}", ORIGIN).await?;
                ("sounds.events".into(), json!({}))
            }
            Op::Preview { pack, name } => {
                let volume = self.current(&proxy).await?.volume;
                return self.play(sound::preview(&self.themes, &pack, &name), volume);
            }
            Op::PlayEvent { name } => {
                let s = self.current(&proxy).await?;
                return self.play(heard(&s, &self.themes, &name), s.volume);
            }
        };
        proxy.set_setting(&key, &value.to_string(), ORIGIN).await
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        let s = self.current(&proxy).await?;
        let mut v = sound::catalog(&s, &self.themes);
        v["clear_voice"] = json!(s.clear_voice);
        v["clear_voice_ready"] = json!(Path::new(NOISE_FILTER).exists());
        for e in v["events"].as_array_mut().into_iter().flatten() {
            let name = e["name"].as_str().unwrap_or("").to_string();
            e["heard"] = json!(heard(&s, &self.themes, &name).is_some());
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests;
