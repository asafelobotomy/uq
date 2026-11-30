//! The night light: warm colours on a schedule, through hyprsunset.
//!
//! uqd works out from `[night]` whether the screen should be warm now
//! (`uq_core::night::temperature_at`) and tells hyprsunset whenever that changes: at a
//! schedule boundary (the main loop's wall-clock timer) and after any settings change.
//! hyprsunset is started the first time warmth is wanted and then left running; it ends with
//! the session.

use crate::service::Desktop;
use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

/// What sets the screen's colour temperature.
#[async_trait]
pub trait NightDriver: Send + Sync {
    /// `Some(kelvin)` warms the screen; `None` puts its own colours back.
    async fn set(&self, kelvin: Option<u16>) -> Result<(), String>;
}

/// No night light at all: the default, so tests never start a program.
pub struct NoNightDriver;

#[async_trait]
impl NightDriver for NoNightDriver {
    async fn set(&self, _kelvin: Option<u16>) -> Result<(), String> {
        Ok(())
    }
}

/// hyprsunset, spoken to through `hyprctl hyprsunset …`.
pub struct Hyprsunset {
    pub hyprctl: String,
    pub hyprsunset: String,
}

impl Default for Hyprsunset {
    fn default() -> Self {
        Self {
            hyprctl: "hyprctl".into(),
            hyprsunset: "hyprsunset".into(),
        }
    }
}

/// How long hyprsunset gets to open its socket after it is started.
const START_WAIT: Duration = Duration::from_millis(1500);

impl Hyprsunset {
    /// One `hyprctl hyprsunset <args>`; hyprctl prints "ok" when hyprsunset took it.
    async fn tell(&self, args: &[&str]) -> Result<(), String> {
        let out = Command::new(&self.hyprctl)
            .arg("hyprsunset")
            .args(args)
            .stdin(Stdio::null())
            .output()
            .await
            .map_err(|e| format!("{}: {e}", self.hyprctl))?;
        let text = String::from_utf8_lossy(&out.stdout);
        if out.status.success() && text.trim() == "ok" {
            Ok(())
        } else {
            Err(text.trim().chars().take(200).collect())
        }
    }

    fn start(&self, kelvin: u16) -> Result<(), String> {
        Command::new(&self.hyprsunset)
            .args(["--temperature", &kelvin.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
            .map_err(|e| format!("{}: {e}", self.hyprsunset))
    }
}

#[async_trait]
impl NightDriver for Hyprsunset {
    async fn set(&self, kelvin: Option<u16>) -> Result<(), String> {
        let Some(k) = kelvin else {
            // Not running means the colours are already the screen's own.
            let _ = self.tell(&["identity"]).await;
            return Ok(());
        };
        let k_text = k.to_string();
        if self.tell(&["temperature", &k_text]).await.is_ok() {
            return Ok(());
        }
        self.start(k)?;
        // It starts at the temperature asked for; a second call only confirms it is up.
        let deadline = tokio::time::Instant::now() + START_WAIT;
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            match self.tell(&["temperature", &k_text]).await {
                Ok(()) => return Ok(()),
                Err(e) if tokio::time::Instant::now() >= deadline => {
                    return Err(format!("hyprsunset didn't answer: {e}"));
                }
                Err(_) => {}
            }
        }
    }
}

/// The driver and what it was last told, kept by [`Desktop`].
pub struct NightState {
    pub(crate) driver: Arc<dyn NightDriver>,
    /// `None` until the first tick; then the temperature in force (`None` inside is "off").
    pub(crate) applied: Option<Option<u16>>,
    /// The last call failed and was logged; the retries stay quiet until one works.
    pub(crate) failing: bool,
}

impl Default for NightState {
    fn default() -> Self {
        Self {
            driver: Arc::new(NoNightDriver),
            applied: None,
            failing: false,
        }
    }
}

impl Desktop {
    /// Warm the screen through `d` instead of not at all (hyprsunset in `main`, a fake in tests).
    pub fn with_night_driver(mut self, d: Arc<dyn NightDriver>) -> Self {
        self.night.driver = d;
        self
    }

    /// Bring the screen's warmth in line with `[night]` at `now`. Returns whether the driver was
    /// told anything. A failure is logged and tried again at the next tick.
    pub async fn tick_night_at<Tz: TimeZone>(&mut self, now: DateTime<Tz>) -> bool {
        let s = &self.state.settings;
        let want = uq_core::night::temperature_at(&s.night, s.weather_location.as_ref(), &now);
        // Before the first tick nothing is known to be warm, so "off" needs no call: a session
        // that never uses the night light never runs hyprctl for it.
        if self.night.applied == Some(want) || (self.night.applied.is_none() && want.is_none()) {
            self.night.applied = Some(want);
            return false;
        }
        match self.night.driver.set(want).await {
            Ok(()) => {
                self.night.applied = Some(want);
                self.night.failing = false;
            }
            Err(e) => {
                if !self.night.failing {
                    tracing::warn!("[NIGHT-001] night light: {e}");
                }
                self.night.failing = true;
            }
        }
        true
    }

    /// When [`Self::tick_night_at`] next has something to do by the clock alone.
    pub fn next_night_event<Tz: TimeZone>(&self, now: DateTime<Tz>) -> Option<DateTime<Utc>> {
        let s = &self.state.settings;
        uq_core::night::next_change(&s.night, s.weather_location.as_ref(), &now)
            .map(|at| at.with_timezone(&Utc))
    }
}

#[cfg(test)]
mod tests;
