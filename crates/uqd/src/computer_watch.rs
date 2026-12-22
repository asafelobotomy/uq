//! Things that go wrong and are easy to miss. uqd follows the journal and says so, with a button
//! that helps ([`crate::notify::acts`]): an app closed because memory ran out or that crashed, a
//! background service that kept stopping, a drive or graphics card in trouble
//! (uq_core::diag::system), and every problem of uQ's or an app's whose code asks for it
//! (`notify`). A code may also have uqd fix it alone (`auto`); then something is only said when
//! that didn't help. A while after login it also says when the computer last stopped without
//! shutting down, or never woke from sleep, once for each time. Settings › Problems keeps all of
//! it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::time::Instant;
use uq_core::diag::journal::{self, Entry};
use uq_core::diag::system::boots::{self, Boot, End};
use uq_core::diag::system::{self, apps};
use uq_core::diag::{Registry, crash, fix};
use uq_core::paths::Paths;

use crate::hypr::HyprSocket;
use crate::notify::{Act, Note, Notifier, acts};

/// The look at how the last start ended waits until login is over.
const START_DELAY: Duration = Duration::from_secs(90);
/// One app closed again and again (a browser's tabs, a build's helpers) is announced this often.
pub const QUIET: Duration = Duration::from_secs(600);
/// Any other problem that is logged again and again, and how long a fix uqd made has to hold.
pub const QUIET_LONG: Duration = Duration::from_secs(6 * 3600);
/// A crash is said after this: apps fall over as a session ends, and one with a report of its
/// own is told about by crashes.rs.
const CRASH_WAIT: Duration = Duration::from_secs(10);
/// How long before following the journal again when `journalctl` stopped.
const AGAIN: Duration = Duration::from_secs(60);
/// The bar starting again this often, in this time, means it can't run.
const BAR_TIMES: usize = 5;
const BAR_CODE: &str = "SHELL-005";
const BAR_WITHIN: Duration = Duration::from_secs(60);
/// `journalctl` stopping this many times without a line read means it can't be followed.
const TRIES: u32 = 3;
/// How long Hyprland shows what the notification server couldn't.
const FALLBACK_MS: u32 = 15_000;

/// What to do about a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Todo {
    Say(Note),
    /// Run the fix of this code, and say this when that fails.
    Fix(String, Note),
    /// Say it unless the program named has a crash report of its own by then.
    Crash(String, Note),
}

/// What the notification for `e`, read from `line`, says.
fn note(e: &Entry, line: &str, reg: &Registry) -> Option<Note> {
    let code = e.code.as_deref()?;
    let c = reg.get(code)?;
    Some(match code {
        "SYS-003" => {
            let n = Note::problem(
                format!("Memory ran out, so {} was closed", e.source),
                "All of it, or a part such as a tab, was closed to keep the computer from freezing.",
            );
            Note {
                buttons: acts::note_for(c).buttons,
                ..n
            }
        }
        "SYS-010" => {
            // "notifd.service kept stopping, …" (system::parse_line).
            let unit = e.message.split(' ').next().unwrap_or_default().to_string();
            Note::problem(
                format!("{} stopped working", e.source),
                "It kept stopping, so it isn't being started any more.",
            )
            .button(
                "Start again",
                Act::Start {
                    unit,
                    system: !line.contains("\"user@"),
                },
            )
        }
        "CRASH-006" => Note::problem(
            format!("{} crashed", e.source),
            "What you hadn't saved in it may be lost. If it keeps happening, update it or report it to its developer.",
        ),
        _ => acts::note_for(c),
    })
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
    /// When the bar was started again lately.
    bar: VecDeque<Instant>,
}

impl Watch {
    /// What to say when the bar was started again at `now`: something once it keeps happening.
    fn bar_restarted(&mut self, reg: &Registry, now: Instant) -> Option<Todo> {
        self.bar.push_back(now);
        self.bar.retain(|t| now.duration_since(*t) < BAR_WITHIN);
        let last = self.told.get(BAR_CODE);
        if self.bar.len() < BAR_TIMES || last.is_some_and(|t| now.duration_since(*t) < QUIET) {
            return None;
        }
        self.told.insert(BAR_CODE.into(), now);
        tracing::error!("[SHELL-005] the bar was started {BAR_TIMES} times in a minute");
        reg.get(BAR_CODE).map(|c| Todo::Say(acts::note_for(c)))
    }

    /// What to do about the journal line `line` at `now`.
    pub fn line(&mut self, line: &str, reg: &Registry, now: Instant) -> Option<Todo> {
        if line.contains("uq-shell.service: Scheduled")
            && journal::parse_line(line, reg).is_some_and(|e| system::bar_restarted(&e.message))
        {
            return self.bar_restarted(reg, now);
        }
        let e = apps::one(line, reg)
            .or_else(|| system::parse_line(line, reg, &mut self.closed))
            .or_else(|| journal::parse_line(line, reg))?;
        let code = e.code.as_deref()?;
        let remedy = &reg.get(code)?.remedy;
        if !(remedy.notify || remedy.auto) {
            return None;
        }
        // An app closed or crashed is told about by its name; any other problem is one problem.
        let (who, quiet) = match code {
            "SYS-003" | "SYS-010" | "CRASH-006" => (e.source.as_str(), QUIET),
            _ => ("", QUIET_LONG),
        };
        let key = format!("{code} {who}");
        let last = self.told.get(&key).copied();
        let before = last.is_some_and(|t| now.duration_since(t) < quiet);
        // What uqd already fixed and is back: that is worth saying, once.
        let failed = format!("{key} again");
        if before && (!remedy.auto || self.told.get(&failed).is_some_and(|t| Some(*t) >= last)) {
            return None;
        }
        self.told.insert(if before { failed } else { key }, now);
        let n = note(&e, line, reg)?;
        Some(match code {
            "CRASH-006" => Todo::Crash(e.source, n),
            _ if remedy.auto && !before => Todo::Fix(code.to_string(), n),
            _ => Todo::Say(n),
        })
    }
}

/// Where what happens is said and remembered.
pub struct Out<'a> {
    pub notifier: &'a dyn Notifier,
    pub hypr: &'a HyprSocket,
    pub state_dir: &'a Path,
}

impl Out<'_> {
    /// Say it in a notification or, when no notification server answers (it may be the service
    /// that stopped), in Hyprland's own.
    async fn say(&self, n: Note) {
        let text = format!("{}. {}", n.summary, n.body);
        if self.notifier.tell(n).await {
            return;
        }
        if let Err(e) = self
            .hypr
            .request(&format!("notify 0 {FALLBACK_MS} 0 {text}"))
            .await
        {
            tracing::debug!("telling through Hyprland: {e}");
        }
    }

    async fn fix(&self, code: String, n: Note, reg: &Registry) {
        let Some(c) = reg.get(&code).cloned() else {
            return;
        };
        let dir = self.state_dir.to_path_buf();
        let done = tokio::task::spawn_blocking(move || fix::fix(&c, &dir))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match done {
            Ok(()) => tracing::info!("{code} was fixed without asking"),
            Err(e) => {
                tracing::debug!("fixing {code}: {e}");
                self.say(n).await;
            }
        }
    }
}

/// Whether `name` left a crash report in the last minutes.
fn has_report(name: &str) -> bool {
    let recent = uq_core::clock::now_secs() - 120;
    crash::scan(&crash::Dirs::from_env())
        .iter()
        .any(|c| c.time >= recent && matches!(&c.kind, crash::Kind::Program(p) if p == name))
}

/// Follow `program` (`journalctl`) with `args` until it ends; whether it said anything.
async fn follow(
    program: &Path,
    args: &[String],
    watch: &mut Watch,
    reg: &Registry,
    out: &Out<'_>,
) -> std::io::Result<bool> {
    let mut child = tokio::process::Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let Some(stdout) = child.stdout.take() else {
        return Ok(false);
    };
    let mut lines = BufReader::new(stdout).lines();
    let mut any = false;
    let mut crashes: VecDeque<(Instant, String, Note)> = VecDeque::new();
    let mut open = true;
    while open || !crashes.is_empty() {
        let due = crashes.front().map(|c| c.0);
        let wait = async {
            match due {
                Some(t) => tokio::time::sleep_until(t).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            l = lines.next_line(), if open => {
                let Ok(Some(l)) = l else {
                    open = false;
                    continue;
                };
                any = true;
                match watch.line(&l, reg, Instant::now()) {
                    Some(Todo::Say(n)) => out.say(n).await,
                    Some(Todo::Fix(code, n)) => out.fix(code, n, reg).await,
                    Some(Todo::Crash(name, n)) => {
                        crashes.push_back((Instant::now() + CRASH_WAIT, name, n));
                    }
                    None => {}
                }
            }
            () = wait => {
                if let Some((_, name, n)) = crashes.pop_front()
                    && !has_report(&name)
                {
                    out.say(n).await;
                }
            }
        }
    }
    let _ = child.wait().await;
    Ok(any)
}

async fn follow_on(program: &Path, args: &[String], reg: &Registry, out: &Out<'_>) {
    let mut watch = Watch::default();
    let mut left = TRIES;
    while left > 0 {
        match follow(program, args, &mut watch, reg, out).await {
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

/// The codes in `reg` that uQ or an app logs and uqd acts on.
fn acted_on(reg: &Registry) -> Vec<&str> {
    reg.all()
        .iter()
        .filter(|c| (c.remedy.notify || c.remedy.auto) && c.area() != "SYS")
        .map(|c| c.id.as_str())
        .collect()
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
    if notifier.tell(Note::problem(summary, body)).await {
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
    let reg = Registry::installed();
    let (computer, coded) = (
        system::follow_args(&reg),
        journal::follow_args(&acted_on(&reg)),
    );
    let out = Out {
        notifier: &*notifier,
        hypr: &hypr,
        state_dir: &dir,
    };
    let program = Path::new("journalctl");
    tokio::join!(
        before,
        follow_on(program, &computer, &reg, &out),
        follow_on(program, &coded, &reg, &out)
    );
}

#[cfg(test)]
#[path = "computer_watch_tests.rs"]
mod tests;
