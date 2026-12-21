//! Things that go wrong outside uQ and are easy to miss (uq_core::diag::system): an app closed
//! because memory ran out, which looks like a crash with no reason, and a background service that
//! kept stopping and isn't started any more. uqd follows the journal for both and says so. A while
//! after login it also says when the computer last stopped without shutting down, or never woke
//! from sleep, once for each time. Settings › Problems keeps all of it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::time::Instant;
use uq_core::diag::Registry;
use uq_core::diag::journal::Entry;
use uq_core::diag::system;
use uq_core::diag::system::boots::{self, Boot, End};
use uq_core::paths::Paths;

use crate::hypr::HyprSocket;
use crate::notify::Notifier;

/// The look at how the last start ended waits until login is over.
const START_DELAY: Duration = Duration::from_secs(90);
/// One app closed again and again (a browser's tabs, a build's helpers) is announced this often.
pub const QUIET: Duration = Duration::from_secs(600);
/// How long before following the journal again when `journalctl` stopped.
const AGAIN: Duration = Duration::from_secs(60);
/// `journalctl` stopping this many times without a line read means it can't be followed.
const TRIES: u32 = 3;
/// How long Hyprland shows what the notification server couldn't.
const FALLBACK_MS: u32 = 15_000;

/// What the notification for `e` says; `None` for what isn't announced.
pub fn notice(e: &Entry) -> Option<(String, String)> {
    match e.code.as_deref()? {
        "SYS-003" => Some((
            format!("Memory ran out, so {} was closed", e.source),
            "All of it, or a part such as a tab, was closed to keep the computer from freezing. Settings › Problems has more.".into(),
        )),
        "SYS-010" => Some((
            format!("{} stopped working", e.source),
            "It kept stopping, so it isn't being started any more. Settings › Problems › Stopped services can start it again.".into(),
        )),
        _ => None,
    }
}

/// What the notification about the last start says.
pub fn last_start_notice(b: &Boot, end: End) -> (String, String) {
    let at = uq_core::clock::local_fmt(b.last_entry / 1_000_000, "%A at %H:%M");
    match end {
        End::Sudden => (
            "The computer didn't shut down last time".into(),
            format!(
                "It stopped on {at}. If you didn't switch it off, Settings › Problems has what was logged before it."
            ),
        ),
        End::Asleep => (
            "The computer didn't wake from sleep".into(),
            format!(
                "It went to sleep on {at} and had to be started again. Settings › Problems says what to try."
            ),
        ),
    }
}

/// Which of the lines read are new enough to say something about.
#[derive(Default)]
pub struct Watch {
    /// Programs already told about, by boot and process (`system::parse_line`).
    closed: HashSet<String>,
    told: HashMap<String, Instant>,
}

impl Watch {
    /// What to announce for the journal line `line` at `now`.
    pub fn line(&mut self, line: &str, reg: &Registry, now: Instant) -> Option<(String, String)> {
        let e = system::parse_line(line, reg, &mut self.closed)?;
        let said = notice(&e)?;
        let key = format!("{} {}", e.code.unwrap_or_default(), e.source);
        if self
            .told
            .get(&key)
            .is_some_and(|t| now.duration_since(*t) < QUIET)
        {
            return None;
        }
        self.told.insert(key, now);
        Some(said)
    }
}

/// Say it in a notification or, when no notification server answers (it may be the service that
/// stopped), in Hyprland's own.
async fn say(said: &(String, String), notifier: &dyn Notifier, hypr: &HyprSocket) {
    if notifier.notify(&said.0, &said.1).await {
        return;
    }
    let text = format!("{}. {}", said.0, said.1);
    if let Err(e) = hypr
        .request(&format!("notify 0 {FALLBACK_MS} 0 {text}"))
        .await
    {
        tracing::debug!("telling through Hyprland: {e}");
    }
}

/// Follow `program` (`journalctl`) until it ends; whether it said anything.
async fn follow(
    program: &Path,
    watch: &mut Watch,
    reg: &Registry,
    notifier: &dyn Notifier,
    hypr: &HyprSocket,
) -> std::io::Result<bool> {
    let mut child = tokio::process::Command::new(program)
        .args(system::follow_args())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let Some(out) = child.stdout.take() else {
        return Ok(false);
    };
    let mut lines = BufReader::new(out).lines();
    let mut any = false;
    while let Ok(Some(l)) = lines.next_line().await {
        any = true;
        if let Some(said) = watch.line(&l, reg, Instant::now()) {
            say(&said, notifier, hypr).await;
        }
    }
    let _ = child.wait().await;
    Ok(any)
}

async fn follow_on(program: &Path, notifier: &dyn Notifier, hypr: &HyprSocket) {
    let mut watch = Watch::default();
    let mut left = TRIES;
    while left > 0 {
        match follow(program, &mut watch, Registry::builtin(), notifier, hypr).await {
            Ok(true) => left = TRIES,
            Ok(false) => left -= 1,
            Err(e) => {
                tracing::debug!("following the journal: {e}");
                return;
            }
        }
        tokio::time::sleep(AGAIN).await;
    }
}

/// Where the last start already told about is remembered (its boot id).
fn told_file(state_dir: &Path) -> PathBuf {
    state_dir.join("unclean-start")
}

/// Say how the last start ended, unless that was said already.
pub async fn last_start(ended: Option<(Boot, End)>, state_dir: &Path, notifier: &dyn Notifier) {
    let Some((b, end)) = ended else { return };
    let file = told_file(state_dir);
    if std::fs::read_to_string(&file).is_ok_and(|t| t.trim() == b.boot_id) {
        return;
    }
    let (summary, body) = last_start_notice(&b, end);
    if notifier.notify(&summary, &body).await {
        let _ = std::fs::create_dir_all(state_dir);
        if let Err(e) = uq_core::atomic::atomic_write(&file, &b.boot_id) {
            tracing::debug!("remembering the last start: {e}");
        }
    }
}

/// Watch until uqd stops.
pub async fn run(notifier: Arc<dyn Notifier>, paths: Paths) {
    let dir = paths
        .state_file
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let hypr = HyprSocket::from_env();
    let before = async {
        tokio::time::sleep(START_DELAY).await;
        let ended = tokio::task::spawn_blocking(boots::previous).await;
        last_start(ended.unwrap_or_default(), &dir, &*notifier).await;
    };
    tokio::join!(
        before,
        follow_on(Path::new("journalctl"), &*notifier, &hypr)
    );
}

#[cfg(test)]
#[path = "computer_watch_tests.rs"]
mod tests;
