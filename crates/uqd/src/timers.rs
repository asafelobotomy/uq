//! Timers and alarms (uq_core::timers): kept by uqd, so they outlive the shell, and rung by the
//! shell (`TimersChanged`; the card with Stop and "5 more minutes" is `shell/timers`). Nothing
//! runs while none is set: the task sleeps on a wall-clock timer until the next one, which also
//! goes off right after a suspend.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use tokio::sync::broadcast;
use uq_core::timers::{self, Entry, Timers};

use crate::dbus::SharedDesktop;
use crate::service::{Desktop, DesktopError, Event};
use crate::walltimer::WallTimer;

/// Without a wall-clock timer, look this often while one is set.
const POLL: Duration = Duration::from_secs(1);

/// The timers with the file they are kept in.
pub(crate) struct Kept {
    file: PathBuf,
    all: Timers,
}

impl Kept {
    pub(crate) fn open(file: PathBuf) -> Self {
        let all = Timers::load(&file);
        Kept { file, all }
    }
}

impl Desktop {
    /// `[{id, name, at, seconds, paused?, time?, days?, off?, ringing?}]` as JSON.
    pub fn timers_json(&self) -> String {
        serde_json::to_string(&self.timers.all.all).expect("timers serialise")
    }

    fn timers_changed(&mut self) {
        if let Err(e) = self.timers.all.save(&self.timers.file) {
            tracing::warn!("[STATE-011] saving the timers and alarms: {e}");
        }
        let _ = self.events.send(Event::TimersChanged(self.timers_json()));
    }

    /// Set the timer or alarm `text` asks for.
    pub fn add_timer(&mut self, text: &str) -> Result<Entry, DesktopError> {
        let how = "Say a length or a time, such as \"timer 10 min tea\" or \"alarm 7:30\".";
        let ask = timers::parse(text).ok_or_else(|| DesktopError::InvalidArgument(how.into()))?;
        let now = jiff::ZonedDateTime::now();
        let added = self.timers.all.add(ask, &now);
        let entry = added.map_err(DesktopError::InvalidArgument)?.clone();
        self.timers_changed();
        Ok(entry)
    }

    /// `remove`, `toggle` (pause or go on; an alarm off or on), `stop` one that rings, or
    /// `snooze` it.
    pub fn change_timer(&mut self, id: &str, what: &str) -> Result<(), DesktopError> {
        let now = jiff::ZonedDateTime::now();
        let done = match what {
            "remove" => self.timers.all.remove(id),
            "toggle" => self.timers.all.toggle(id, &now),
            "stop" => self.timers.all.stop(id, false, &now),
            "snooze" => self.timers.all.stop(id, true, &now),
            _ => {
                return Err(DesktopError::InvalidArgument(format!(
                    "unknown change {what:?} (expected remove, toggle, stop or snooze)"
                )));
            }
        };
        if !done {
            return Err(DesktopError::InvalidArgument(
                "That timer isn't there any more.".into(),
            ));
        }
        self.timers_changed();
        Ok(())
    }

    /// Ring what is due. The ones that came while the computer was off, too late to ring, are
    /// returned to be told about.
    fn ring(&mut self, now: &jiff::ZonedDateTime) -> Vec<Entry> {
        let (rings, missed) = self.timers.all.due(now);
        if !rings.is_empty() || !missed.is_empty() {
            self.timers_changed();
        }
        missed
    }
}

/// "Tea" or "A 10 minutes timer".
fn title(e: &Entry) -> String {
    match (&e.time, e.name.as_str()) {
        (_, name) if !name.is_empty() => name.to_string(),
        (Some(time), _) => format!("Alarm at {time}"),
        (None, _) => format!("Timer for {}", timers::length_text(e.seconds)),
    }
}

/// Wait for the next timer, or for one to be changed, until uqd stops.
pub async fn run(shared: SharedDesktop) {
    let mut events = shared.lock().await.subscribe();
    let mut wall = WallTimer::new().ok();
    loop {
        let (missed, next, notifier) = {
            let mut d = shared.lock().await;
            let missed = d.ring(&jiff::ZonedDateTime::now());
            (missed, d.timers.all.next(), d.notifier.clone())
        };
        for e in missed {
            let body = "The computer was off or asleep when it was due.";
            notifier
                .notify(&format!("Missed: {}", title(&e)), body)
                .await;
        }
        let at = next.map(|s| {
            SystemTime::UNIX_EPOCH + Duration::from_secs(u64::try_from(s).unwrap_or_default())
        });
        let due = async {
            match (&mut wall, at) {
                (Some(t), at) => t.wait(at).await.map(|_| ()).is_err(),
                (None, Some(_)) => {
                    tokio::time::sleep(POLL).await;
                    false
                }
                (None, None) => std::future::pending().await,
            }
        };
        tokio::select! {
            failed = due => if failed {
                tracing::warn!("[WATCH-001] the wall-clock timer ended; checking every second while a timer is set");
                wall = None;
            },
            () = changed(&mut events) => {}
        }
    }
}

/// The timers changed (or an event was missed, which may have been that).
async fn changed(events: &mut broadcast::Receiver<Event>) {
    loop {
        match events.recv().await {
            Ok(Event::TimersChanged(_)) | Err(broadcast::error::RecvError::Lagged(_)) => return,
            Ok(_) => {}
            Err(broadcast::error::RecvError::Closed) => std::future::pending().await,
        }
    }
}

#[cfg(test)]
#[path = "timers_tests.rs"]
mod tests;
