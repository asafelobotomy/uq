//! The Problems page (docs/diagnostics.md): crashes, each with a report to copy or open, services
//! that stopped, and what went wrong lately in uQ, in apps with code files and in the computer
//! itself, one card per problem with what it means and what to do ([`view`] puts it together).
//! Everything is read from files, the journal and systemd; nothing here needs uqd.

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::{Mutex, Notify};
use uq_core::diag::crash::{self, Dirs};
use uq_core::diag::journal::{self, Entry, Query};
use uq_core::diag::redact::Redactor;
use uq_core::diag::services::{self, Service};
use uq_core::diag::{Code, Registry, Severity, fix, report};
use uq_core::integration::watch::watch_dirs;
use uq_core::paths::Paths;

use super::runner::PageLogic;
use super::sysbus::{SystemBus, failure};

/// How far back the page looks unless asked otherwise.
pub const DEFAULT_HOURS: u32 = 24;
const COPIED: &str = "Report copied. Paste it into an issue or a message; window titles and names are already taken out.";
/// The journal is read again this often while the page is open.
const JOURNAL_EVERY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub enum Op {
    Refresh,
    /// Copy a crash's report, or a report on now with `id` "".
    Copy {
        id: String,
    },
    /// Open a crash's report (or a new report on now) in the text editor.
    Open {
        id: String,
    },
    /// Dismiss a crash and the ones like it, or every crash with `id` "".
    Dismiss {
        id: String,
    },
    /// Leave a problem or a stopped service off the page, or show it again.
    Hide {
        key: String,
        on: bool,
    },
    /// Start a service that stopped again.
    StartService {
        unit: String,
        system: bool,
    },
    /// Run the fix of a problem code (uq_core::diag::fix).
    Fix {
        code: String,
    },
    /// Copy a report about the app a problem code belongs to, or about uQ.
    ReportOn {
        code: String,
    },
    /// Look back this many hours (1 to 168).
    SetHours {
        hours: u32,
    },
    /// Have every drive read its health again.
    CheckDrives,
    /// Set a group of duplicate apps aside, or bring them all back (`sig` "", `on` false).
    IgnoreDupe {
        sig: String,
        on: bool,
    },
    /// Remove one copy of an app installed more than once.
    RemoveCopy {
        sig: String,
        id: String,
    },
}

pub struct ProblemsState {
    dirs: Dirs,
    paths: Paths,
    reg: Registry,
    dupes: Arc<dupes::Dupes>,
    drives: drives::Drives,
    /// Where [`hidden::Hidden`] is kept.
    state_dir: std::path::PathBuf,
    hours: AtomicU32,
    write: Mutex<()>,
    notice: StdMutex<(u64, String)>,
    /// Puts text on the clipboard; `wl-copy` normally.
    copy: fn(&str) -> Result<(), String>,
    /// Opens a file; `xdg-open` normally.
    open: fn(&std::path::Path) -> Result<(), String>,
    /// Reads the journal; `journalctl` normally.
    read: fn(&Query, &Registry) -> std::io::Result<Vec<Entry>>,
    /// The services that stopped, and starting one (`unit`, `system`); systemd normally.
    stopped: fn() -> Vec<Service>,
    start: fn(&str, bool) -> Result<(), String>,
}

pub fn xdg_open(path: &std::path::Path) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|e| format!("couldn't open the report: {e}"))
}

impl ProblemsState {
    pub fn new(_conn: zbus::Connection) -> Self {
        Self::with(Dirs::from_env(), Paths::from_env(), Registry::installed())
    }

    pub fn with(dirs: Dirs, paths: Paths, reg: Registry) -> Self {
        let state_dir = paths.state_file.parent().map_or_else(
            || std::path::PathBuf::from("."),
            std::path::Path::to_path_buf,
        );
        ProblemsState {
            dirs,
            paths,
            reg,
            dupes: Arc::new(dupes::Dupes::new(state_dir.clone())),
            state_dir,
            drives: drives::Drives::new(SystemBus::system()),
            hours: AtomicU32::new(DEFAULT_HOURS),
            write: Mutex::new(()),
            notice: StdMutex::new((0, String::new())),
            copy: fix::copy,
            open: xdg_open,
            read: journal::read,
            stopped: services::read,
            start: services::start_again,
        }
    }

    #[cfg(test)]
    pub fn with_dupes(mut self, d: dupes::Dupes) -> Self {
        self.dupes = Arc::new(d);
        self
    }

    #[cfg(test)]
    pub fn with_drives(mut self, d: drives::Drives) -> Self {
        self.drives = d;
        self
    }

    #[cfg(test)]
    pub fn with_io(
        mut self,
        copy: fn(&str) -> Result<(), String>,
        open: fn(&std::path::Path) -> Result<(), String>,
        read: fn(&Query, &Registry) -> std::io::Result<Vec<Entry>>,
    ) -> Self {
        self.copy = copy;
        self.open = open;
        self.read = read;
        self
    }

    #[cfg(test)]
    pub fn with_services(
        mut self,
        stopped: fn() -> Vec<Service>,
        start: fn(&str, bool) -> Result<(), String>,
    ) -> Self {
        self.stopped = stopped;
        self.start = start;
        self
    }

    /// The code a button of the page is about. Only what the installed lists say is ever run.
    fn code(&self, id: &str) -> zbus::Result<Code> {
        let c = self.reg.get(id).cloned();
        c.ok_or_else(|| failure("that problem isn't known any more"))
    }

    fn say(&self, text: impl Into<String>) {
        let mut n = self.notice.lock().unwrap();
        *n = (n.0 + 1, text.into());
    }

    /// [`report_for`] off the async threads (it reads files and runs commands).
    async fn report(&self, id: String) -> zbus::Result<(std::path::PathBuf, String)> {
        let (d, p, r) = (self.dirs.clone(), self.paths.clone(), self.reg.clone());
        tokio::task::spawn_blocking(move || report_for(&d, &p, &r, &id))
            .await
            .map_err(|e| failure(e.to_string()))?
            .map_err(failure)
    }
}

/// The saved report for crash `id` (written now if it hasn't been), or a new one on now for "".
/// Its path and text.
pub fn report_for(
    dirs: &Dirs,
    paths: &Paths,
    reg: &Registry,
    id: &str,
) -> Result<(std::path::PathBuf, String), String> {
    if id.is_empty() {
        let input = report::gather(None, reg, paths, &Redactor::from_env());
        let text = report::render(&input, reg);
        let p = report::save_now(paths, input.made, &text).map_err(|e| e.to_string())?;
        return Ok((p, text));
    }
    let c = crash::find(dirs, id).ok_or("that crash is no longer there")?;
    let p = c.report_path();
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(_) => {
            report::write_for(&c, reg, paths).map_err(|e| e.to_string())?;
            std::fs::read_to_string(&p).map_err(|e| e.to_string())?
        }
    };
    Ok((p, text))
}

impl PageLogic for ProblemsState {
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
        match op {
            Op::Refresh => Ok(()),
            Op::SetHours { hours } => {
                self.hours.store(hours.clamp(1, 168), Ordering::Relaxed);
                Ok(())
            }
            Op::Dismiss { id } => {
                let all = crash::scan(&self.dirs);
                let like = all.iter().find(|c| c.id == id);
                if like.is_none() && !id.is_empty() {
                    return Err(failure("that crash is no longer there"));
                }
                all.iter()
                    .filter(|c| !c.dismissed && like.is_none_or(|l| view::same_crash(l, c)))
                    .try_for_each(crash::dismiss)
                    .map_err(|e| failure(e.to_string()))
            }
            Op::Hide { key, on } => hidden::Hidden::set(&self.state_dir, &key, on).map_err(failure),
            Op::StartService { unit, system } => {
                let (stopped, start) = (self.stopped, self.start);
                let name = tokio::task::spawn_blocking(move || {
                    // The page's word isn't trusted: only a service that stopped is started.
                    let s = stopped()
                        .into_iter()
                        .find(|s| s.unit == unit && s.system == system)
                        .ok_or("that service isn't stopped any more")?;
                    start(&s.unit, s.system).map(|()| s.name)
                })
                .await
                .map_err(|e| failure(e.to_string()))?
                .map_err(failure)?;
                self.say(format!(
                    "Starting {name} again. If it stops once more, it is listed here again."
                ));
                Ok(())
            }
            Op::Fix { code } => {
                let c = self.code(&code)?;
                let (dir, label) = (self.state_dir.clone(), c.remedy.label().to_string());
                tokio::task::spawn_blocking(move || fix::fix(&c, &dir))
                    .await
                    .map_err(|e| failure(e.to_string()))?
                    .map_err(failure)?;
                self.say(format!(
                    "{label}: done. If the problem comes back, it is listed here again."
                ));
                Ok(())
            }
            Op::ReportOn { code } => {
                let app = self.code(&code)?.owner;
                let (d, p, r) = (self.dirs.clone(), self.paths.clone(), self.reg.clone());
                let text = tokio::task::spawn_blocking(move || match report::find_app(&r, &app) {
                    Some(a) => {
                        let input = report::gather_app(a, &r, &p, &d, &Redactor::from_env());
                        Ok(report::render(&input, &r))
                    }
                    None => report_for(&d, &p, &r, "").map(|(_, text)| text),
                })
                .await
                .map_err(|e| failure(e.to_string()))?
                .map_err(failure)?;
                (self.copy)(&text).map_err(failure)?;
                self.say(COPIED);
                Ok(())
            }
            Op::Copy { id } => {
                let (path, text) = self.report(id).await?;
                match (self.copy)(&text) {
                    Ok(()) => {
                        self.say(COPIED);
                        Ok(())
                    }
                    Err(e) => Err(failure(format!(
                        "{e}. The report is saved in {}",
                        path.display()
                    ))),
                }
            }
            Op::Open { id } => {
                let (path, _) = self.report(id).await?;
                (self.open)(&path).map_err(failure)
            }
            Op::CheckDrives => self.drives.check().await,
            Op::IgnoreDupe { sig, on } => self.dupes.ignore(&sig, on).map_err(failure),
            Op::RemoveCopy { sig, id } => {
                let d = self.dupes.clone();
                let said = tokio::task::spawn_blocking(move || d.remove(&sig, &id))
                    .await
                    .map_err(|e| failure(e.to_string()))?
                    .map_err(failure)?;
                self.say(said);
                Ok(())
            }
        }
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let hours = self.hours.load(Ordering::Relaxed);
        let (dirs, reg, read) = (self.dirs.clone(), self.reg.clone(), self.read);
        let (dupes, stopped) = (self.dupes.clone(), self.stopped);
        let state_dir = self.state_dir.clone();
        let mut v = tokio::task::spawn_blocking(move || {
            let q = Query {
                since: Some(format!("-{hours}h")),
                min: Severity::Warn,
                ..Query::default()
            };
            let entries = read(&q, &reg).unwrap_or_default();
            let hidden = hidden::Hidden::load(&state_dir);
            let fixed = fix::Fixed::load(&state_dir);
            let entries = view::not_fixed(entries, &fixed);
            let crashes = crash::scan(&dirs);
            let mut v = view::state(&crashes, entries, &stopped(), &hidden, &reg, hours);
            v["duplicates"] = dupes.state();
            v
        })
        .await
        .map_err(|e| failure(e.to_string()))?;
        v["driveHealth"] = self.drives.state().await;
        let (seq, text) = self.notice.lock().unwrap().clone();
        v["notice"] = json!({"seq": seq, "text": text});
        Ok(v)
    }

    /// New crash folders as they appear, and the journal every half minute.
    fn watch(&self, changed: Arc<Notify>) -> impl Future<Output = ()> + Send {
        let dirs = vec![self.dirs.quickshell.clone(), self.dirs.uq.clone()];
        async move {
            let mut rx = watch_dirs(dirs, Duration::from_secs(1)).ok();
            let mut tick = tokio::time::interval(JOURNAL_EVERY);
            tick.tick().await;
            loop {
                tokio::select! {
                    got = async {
                        match &mut rx {
                            Some(r) => r.recv().await,
                            None => std::future::pending().await,
                        }
                    } => {
                        if got.is_none() {
                            rx = None;
                        }
                    }
                    _ = tick.tick() => {}
                }
                changed.notify_one();
            }
        }
    }
}

mod drives;
mod dupes;
mod hidden;
mod view;

#[cfg(test)]
mod tests;
