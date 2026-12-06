//! `uqctl lock-guard` (uq-lock-guard.service): the lock screen's safety net, independent of the
//! shell.
//!
//! The shell starts uq-lock for Super+L, idle, logind's `Lock` and before sleep, and restarts it
//! while the session is locked. Two cases slip past it, and this guard covers both:
//!
//! - The shell is down (restarting, crashed) when logind asks to lock or to sleep. The guard holds
//!   its own logind delay inhibitor, starts uq-lock and lets the sleep go ahead only once Hyprland
//!   reports the session locked (or logind's own limit nears).
//! - Hyprland crashed while locked. start-hyprland brings it back locked but in safe mode, without
//!   uQ's config, so nothing starts the shell or the lock and the screen shows Hyprland's "lock
//!   missing" page. The guard outlives the compositor, reconnects to the new one, sees the session
//!   locked with no uq-lock running and starts it (uq-lock-run lets it take over the lock).
//!
//! The guard only ever starts the lock; nothing here can unlock.

use crate::bridge::locknotify;
use crate::bridge::logind::Logind;
use crate::bridge::protocol::Outbound;
use std::ffi::OsString;
use std::process::{ExitCode, Stdio};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// How often the guard checks that uq-lock runs while the session is locked.
pub const CHECK_EVERY: Duration = Duration::from_secs(3);
/// After Hyprland reports the session locked, how long a pending sleep waits for the lock
/// screen to draw before the guard lets it go ahead.
pub const SETTLE: Duration = Duration::from_millis(1000);
/// The longest wait between attempts to reach a compositor that has gone away.
pub const MAX_RECONNECT: Duration = Duration::from_secs(10);

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Hyprland's lock state (hyprland-lock-notify), or `None` when the compositor went away.
    Locked(Option<bool>),
    /// logind's `PrepareForSleep`.
    Sleep(bool),
    /// logind's `Lock` for our session.
    LockRequested,
    /// The periodic check (`CHECK_EVERY`), with whether uq-lock.service is running.
    Check { unit_active: bool },
}

/// What to do about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Start uq-lock.service.
    StartLock,
    /// Let a pending sleep go ahead after `SETTLE` (if it is still pending then).
    SleepReadySoon,
}

/// The guard's state: what Hyprland last said, and whether a sleep waits on the lock.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Guard {
    /// `None` until a compositor reported, and while none is connected.
    pub locked: Option<bool>,
    pub sleep_pending: bool,
}

impl Guard {
    /// One event. Never returns anything that unlocks.
    pub fn step(&mut self, ev: Event) -> Vec<Action> {
        match ev {
            Event::Locked(state) => {
                self.locked = state;
                if state == Some(true) && self.sleep_pending {
                    return vec![Action::SleepReadySoon];
                }
                vec![]
            }
            Event::Sleep(true) => {
                self.sleep_pending = true;
                if self.locked == Some(true) {
                    vec![Action::SleepReadySoon]
                } else {
                    vec![Action::StartLock]
                }
            }
            Event::Sleep(false) => {
                self.sleep_pending = false;
                vec![]
            }
            Event::LockRequested => {
                if self.locked == Some(true) {
                    vec![]
                } else {
                    vec![Action::StartLock]
                }
            }
            Event::Check { unit_active } => {
                if self.locked == Some(true) && !unit_active {
                    vec![Action::StartLock]
                } else {
                    vec![]
                }
            }
        }
    }
}

/// The wait before the `attempt`-th reconnect (from 0): 1 s, doubling, at most `MAX_RECONNECT`.
pub fn reconnect_delay(attempt: u32) -> Duration {
    let secs = 1u64 << attempt.min(4);
    Duration::from_secs(secs).min(MAX_RECONNECT)
}

/// `WAYLAND_DISPLAY` from `systemctl --user show-environment` output, if set there.
pub fn display_from_env_dump(dump: &str) -> Option<OsString> {
    dump.lines()
        .filter_map(|l| l.strip_prefix("WAYLAND_DISPLAY="))
        .map(|v| v.trim().trim_matches('\'').trim_matches('"'))
        .find(|v| !v.is_empty())
        .map(OsString::from)
}

mod run;
pub use run::main;

#[cfg(test)]
mod tests;
