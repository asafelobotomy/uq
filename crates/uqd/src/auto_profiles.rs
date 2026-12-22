//! Profiles that switch themselves: watches the machine for the rules in `auto_profiles`
//! (uq_core::profile::auto) and turns profiles, and noti-fi's hold on notifications, on and off.
//!
//! Nothing runs on a timer: only what the rules need is watched. Windows come from Hyprland's
//! event socket, the battery from UPower's signals, screens and settings from the desktop's own
//! events, and the clock from a wall-clock timer set for the next start or end time.
//!
//! What a rule changed is kept in `~/.local/state/uq/auto-profiles.json`, so it is still put back
//! after a restart; Settings › Profiles reads it to show which rule is in force.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use futures_util::StreamExt;
use serde_json::Value;
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;
use uq_core::atomic::atomic_write;
use uq_core::games;
use uq_core::paths::Paths;
use uq_core::profile::auto::{
    AutoProfiles, DND, MEMO_FILE, Memo, Now, Step, decide, other_screens,
};

use crate::background::watch::follow_windows;
use crate::dbus::SharedDesktop;
use crate::walltimer::WallTimer;

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
const BATTERY_PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
/// A service or program that doesn't answer counts as not there.
const ANSWER: Duration = Duration::from_secs(3);
/// Without a wall-clock timer.
const POLL: Duration = Duration::from_secs(60);

/// Whether uqd runs on the battery, and how full it is. None each: no battery, or no UPower.
pub async fn battery(system: &zbus::Connection) -> (Option<bool>, Option<u8>) {
    let read = async {
        let display = zbus::Proxy::new(
            system,
            UPOWER,
            BATTERY_PATH,
            "org.freedesktop.UPower.Device",
        )
        .await?;
        if !display.get_property::<bool>("IsPresent").await? {
            return Ok((None, None));
        }
        let level = display.get_property::<f64>("Percentage").await?;
        let power = zbus::Proxy::new(system, UPOWER, UPOWER_PATH, UPOWER).await?;
        let on = power.get_property::<bool>("OnBattery").await?;
        // Rounded down, so "below 20 %" is true at 19.6.
        let level = (0..=100u8).rev().find(|n| f64::from(*n) <= level);
        Ok::<_, zbus::Error>((Some(on), level))
    };
    match tokio::time::timeout(ANSWER, read).await {
        Ok(Ok(b)) => b,
        Ok(Err(e)) => {
            tracing::debug!("reading the battery: {e}");
            (None, None)
        }
        Err(_) => (None, None),
    }
}

/// Nudge `tx` whenever the battery changes, until the task is dropped.
async fn follow_battery(system: zbus::Connection, tx: mpsc::Sender<()>) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(UPOWER)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .path_namespace(UPOWER_PATH)
        .build();
    let Ok(rule) = rule else {
        return;
    };
    let Ok(mut signals) = zbus::MessageStream::for_match_rule(rule, &system, None).await else {
        return;
    };
    while signals.next().await.is_some() {
        // A full channel already has a nudge waiting.
        let _ = tx.try_send(());
    }
}

/// noti-fi's `notify` command, and what it holds back now.
struct Notify {
    program: String,
}

impl Notify {
    async fn run(&self, args: &[&str]) -> Option<String> {
        let run = tokio::process::Command::new(&self.program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .kill_on_drop(true)
            .output();
        let out = tokio::time::timeout(ANSWER, run).await.ok()?.ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// [`DND`], the focus mode or "" for neither; None when noti-fi isn't there.
    async fn now(&self) -> Option<String> {
        let v: Value = serde_json::from_str(&self.run(&["dnd", "status", "--json"]).await?).ok()?;
        Some(if v["dnd"] == true {
            DND.into()
        } else {
            v["focus"].as_str().unwrap_or_default().into()
        })
    }

    async fn set(&self, from: &str, to: &str) {
        if from == DND {
            self.run(&["dnd", "off"]).await;
        } else if !from.is_empty() && (to.is_empty() || to == DND) {
            self.run(&["focus", "off"]).await;
        }
        let done = match to {
            "" => return,
            DND => self.run(&["dnd", "on"]).await,
            mode => self.run(&["focus", mode]).await,
        };
        if done.is_none() {
            tracing::warn!("[STATE-010] noti-fi didn't take the focus mode {to:?}");
        }
    }
}

pub fn load(file: &Path) -> Memo {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save(file: &Path, memo: &Memo) {
    let text = serde_json::to_string(memo).expect("the memo serialises");
    if let Err(e) = atomic_write(file, &text) {
        tracing::warn!("[STATE-009] saving which automatic profile is on: {e}");
    }
}

/// The parts that are watched only while a rule needs them.
#[derive(Default)]
struct Watches {
    windows: Option<JoinHandle<()>>,
    battery: Option<JoinHandle<()>>,
}

fn keep(slot: &mut Option<JoinHandle<()>>, wanted: bool, start: impl FnOnce() -> JoinHandle<()>) {
    match slot {
        Some(t) if !wanted => {
            t.abort();
            *slot = None;
        }
        None if wanted => *slot = Some(start()),
        _ => {}
    }
}

struct Watcher {
    shared: SharedDesktop,
    system: Option<zbus::Connection>,
    /// Hyprland's event socket.
    events: Option<PathBuf>,
    notify: Notify,
    file: PathBuf,
    memo: Memo,
    watches: Watches,
    nudge: mpsc::Sender<()>,
}

impl Watcher {
    async fn look(&self, rules: &AutoProfiles, clock: &jiff::ZonedDateTime) -> Now {
        let comp = self.shared.lock().await.comp.clone();
        let game = rules.needs_windows()
            && comp
                .clients()
                .await
                .is_ok_and(|c| games::any_open(&serde_json::from_str(&c).unwrap_or_default()));
        let (battery, level) = match &self.system {
            Some(c) if rules.needs_battery() => battery(c).await,
            _ => (None, None),
        };
        let screens = if rules.rules.iter().any(|r| r.screen.is_some()) {
            let monitors = comp.monitors().await.unwrap_or_default();
            other_screens(&serde_json::from_str(&monitors).unwrap_or_default())
        } else {
            Vec::new()
        };
        Now {
            game,
            battery,
            level,
            screens,
            day: clock.weekday().to_monday_one_offset().unsigned_abs(),
            minute: u16::from(clock.hour().unsigned_abs()) * 60
                + u16::from(clock.minute().unsigned_abs()),
        }
    }

    fn watch(&mut self, rules: &AutoProfiles) {
        let tx = self.nudge.clone();
        if let Some(path) = self.events.clone() {
            keep(&mut self.watches.windows, rules.needs_windows(), || {
                let tx = tx.clone();
                tokio::spawn(follow_windows(path, move || {
                    let _ = tx.try_send(());
                    std::future::ready(())
                }))
            });
        }
        if let Some(system) = self.system.clone() {
            keep(&mut self.watches.battery, rules.needs_battery(), || {
                tokio::spawn(follow_battery(system, tx.clone()))
            });
        }
    }

    async fn system_bus(&mut self, rules: &AutoProfiles) {
        if rules.needs_battery() && self.system.is_none() {
            self.system = zbus::Connection::system().await.ok();
        }
    }

    /// Look at the rules once and do what they say. Returns when the clock next matters.
    async fn pass(&mut self) -> Option<SystemTime> {
        let (rules, profile) = {
            let d = self.shared.lock().await;
            let on = d.active_profile().map(|a| a.id.clone());
            (d.state.auto_profiles.clone(), on.unwrap_or_default())
        };
        self.system_bus(&rules).await;
        self.watch(&rules);
        if rules.is_empty() && self.memo == Memo::default() {
            return None;
        }
        let clock = jiff::ZonedDateTime::now();
        let now = self.look(&rules, &clock).await;
        // noti-fi is asked only when a rule has set it or may.
        let set = self.memo.on.as_ref().and_then(|o| o.notifications.clone());
        let asks = set.is_some() || rules.rules.iter().any(|r| r.notifications.is_some());
        let held = if asks { self.notify.now().await } else { None };
        let is = held
            .clone()
            .unwrap_or_else(|| set.map(|(to, _)| to).unwrap_or_default());
        let mut memo = self.memo.clone();
        let step = decide(&rules.rules, &now, &profile, &is, &mut memo);
        if memo != self.memo {
            // Saved first: a crash in between must not lose what to put back.
            save(&self.file, &memo);
            self.memo = memo;
        }
        self.apply(step, &is, held.is_some()).await;
        let wait = rules.next_change(now.minute)?;
        let at = SystemTime::now() + Duration::from_secs(u64::from(wait) * 60);
        // To the whole minute, plus one second so the timer never fires just before it.
        Some(
            at - Duration::from_secs(u64::from(clock.second().unsigned_abs()))
                + Duration::from_secs(1),
        )
    }

    async fn apply(&mut self, step: Step, held: &str, has_notify: bool) {
        if let Some(id) = step.profile {
            let mut d = self.shared.lock().await;
            let done = if id.is_empty() {
                d.profile_off().await
            } else {
                d.apply_profile(&id).await
            };
            match done {
                Ok(_) => tracing::info!("automatic profile: {id:?} is on"),
                Err(e) => tracing::warn!("[STATE-010] turning on the profile {id:?}: {e}"),
            }
        }
        if let Some(to) = step.notifications
            && has_notify
        {
            self.notify.set(held, &to).await;
        }
    }
}

/// Wait for the clock to reach `at`, or for it to be set; without a timer, look each minute.
async fn clock(timer: &mut Option<WallTimer>, at: Option<SystemTime>) {
    match timer {
        Some(t) => {
            if let Err(e) = t.wait(at).await {
                tracing::warn!("[WATCH-001] wall-clock timer: {e}; checking every minute");
                *timer = None;
            }
        }
        None if at.is_some() => tokio::time::sleep(POLL).await,
        None => std::future::pending().await,
    }
}

/// Follow the rules until uqd stops. `events` is Hyprland's event socket.
pub async fn run(shared: SharedDesktop, events: Option<PathBuf>, paths: Paths) {
    let (nudge, mut nudged) = mpsc::channel(1);
    let mut desktop = shared.lock().await.subscribe();
    let file = paths.state_file.with_file_name(MEMO_FILE);
    let mut w = Watcher {
        shared,
        system: None,
        events,
        notify: Notify {
            program: "notify".into(),
        },
        memo: load(&file),
        file,
        watches: Watches::default(),
        nudge,
    };
    let mut timer = WallTimer::new().ok();
    loop {
        let at = w.pass().await;
        tokio::select! {
            r = desktop.recv() => {
                if matches!(r, Err(broadcast::error::RecvError::Closed)) {
                    return;
                }
                // One change sends several events.
                while desktop.try_recv().is_ok() {}
            }
            _ = nudged.recv() => {}
            () = clock(&mut timer, at) => {}
        }
    }
}

#[cfg(test)]
#[path = "auto_profiles_tests.rs"]
mod tests;
