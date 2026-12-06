//! Playing one sound file in the background: PipeWire's `pw-play`, else PulseAudio's `paplay`.
//! The player is left to finish on its own; a thread reaps it.

use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, thiserror::Error)]
pub enum PlayError {
    #[error("no sound player found (install pipewire or pulseaudio-utils)")]
    NoPlayer,
    #[error("couldn't start {0}: {1}")]
    Spawn(&'static str, std::io::Error),
}

/// The volume as the players take it: 0 to 1.
pub fn volume_factor(volume: u8) -> f64 {
    f64::from(volume.min(100)) / 100.0
}

fn on_path(cmd: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
}

/// Start playing `file` at `volume` percent and return at once. The stream is marked as an
/// event sound, so the sound server can treat it apart from music.
pub fn play_file(file: &Path, volume: u8) -> Result<(), PlayError> {
    let v = volume_factor(volume);
    let (name, mut cmd) = if on_path("pw-play") {
        let mut c = Command::new("pw-play");
        c.arg("--volume")
            .arg(format!("{v:.2}"))
            .arg("--media-role")
            .arg("Notification")
            .arg("--")
            .arg(file);
        ("pw-play", c)
    } else if on_path("paplay") {
        let mut c = Command::new("paplay");
        c.arg(format!("--volume={}", (v * 65536.0).round() as u32))
            .arg("--property=media.role=event")
            .arg(file);
        ("paplay", c)
    } else {
        return Err(PlayError::NoPlayer);
    };
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| PlayError::Spawn(name, e))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
