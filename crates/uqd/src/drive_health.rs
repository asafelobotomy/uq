//! A drive that starts to fail (uq_core::drive_health): a while after login and every hour, uqd
//! looks at what each drive reports about itself and says so when something is wrong, once per
//! problem and again when it gets worse. Settings › Problems lists every drive. Without udisks2,
//! or on a virtual machine, there is nothing to read and nothing is said.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use uq_core::drive_health::udisks::{self, Ask};
use uq_core::drive_health::{self, Finding, Kind, Level, Record, Report};
use uq_core::paths::Paths;

use crate::notify::{Note, Notifier};

/// The first look waits until login is over.
const START_DELAY: Duration = Duration::from_secs(120);
/// UDisks2 has every awake drive read its health again each ten minutes; an hour is soon enough,
/// and finds a drive plugged in since.
const EVERY: Duration = Duration::from_secs(3600);
/// A drive that is failing can take long to answer.
const READ_TIMEOUT: Duration = Duration::from_secs(120);

/// "hard disk", "SSD", "drive".
fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Hdd => "hard disk",
        Kind::Ssd => "SSD",
        Kind::Other => "drive",
    }
}

/// What the notification for the drive `r` says about `new`, its new findings (worst first).
pub fn notice(r: &Report, new: &[Finding]) -> (String, String) {
    let what = format!("{} {}", kind(r.kind), r.name);
    let summary = if r.level == Level::Failing {
        format!("Your {what} is failing")
    } else {
        format!("Your {what} needs a look")
    };
    let why = new.first().map_or("", |f| f.text.as_str());
    let holds = match r.holds.as_slice() {
        [] => String::new(),
        [one] => format!(" It holds {one}."),
        [a, b, ..] => format!(" It holds {a} and {b}."),
    };
    (
        summary,
        format!("{why}{holds} {} See Settings › Problems.", r.advice),
    )
}

/// Announce what is new in `reports` and remember what got through; the rest is tried again.
pub async fn announce(reports: &[Report], state_dir: &Path, notifier: &dyn Notifier) {
    let before = Record::load(state_dir);
    let mut rec = before.clone();
    for r in reports {
        let new = rec.take_new(r);
        if new.is_empty() {
            continue;
        }
        let (summary, body) = notice(r, &new);
        let keys: Vec<&str> = new.iter().map(|f| f.key).collect();
        let keys = keys.join(", ");
        let told = if r.level == Level::Failing {
            tracing::error!("[DRIVE-002] {} is failing: {keys}", r.name);
            let note = Note {
                urgent: true,
                ..Note::problem(summary, body)
            };
            notifier.tell(note).await
        } else {
            tracing::warn!("[DRIVE-003] {} needs a look: {keys}", r.name);
            notifier.tell(Note::problem(summary, body)).await
        };
        if !told {
            match before.announced.get(&r.id) {
                Some(old) => rec.announced.insert(r.id.clone(), old.clone()),
                None => rec.announced.remove(&r.id),
            };
        }
    }
    if rec != before
        && let Err(e) = rec.save(state_dir)
    {
        tracing::warn!(
            "[DRIVE-001] saving which drive warnings were given: {e}; they may be given again"
        );
    }
}

/// Read every drive once, on the system bus or the one at `address` (tests).
pub async fn pass(address: Option<&str>, state_dir: &Path, notifier: &dyn Notifier) {
    let read = async {
        let conn = match address {
            None => zbus::Connection::system().await?,
            Some(a) => zbus::connection::Builder::address(a).build().await?,
        };
        udisks::read(&conn, Ask::IfOld).await
    };
    match tokio::time::timeout(READ_TIMEOUT, read).await {
        Ok(Ok(drives)) => {
            let reports: Vec<Report> = drives.into_iter().map(drive_health::grade).collect();
            announce(&reports, state_dir, notifier).await;
        }
        // Most often udisks2 isn't installed; Settings › Problems says so.
        Ok(Err(e)) => tracing::debug!("reading drive health: {e}"),
        Err(_) => tracing::debug!("reading drive health: no answer"),
    }
}

/// Look after login and then every hour, until uqd stops.
pub async fn run(notifier: Arc<dyn Notifier>, paths: Paths) {
    tokio::time::sleep(START_DELAY).await;
    let dir = paths
        .state_file
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    loop {
        pass(None, &dir, &*notifier).await;
        tokio::time::sleep(EVERY).await;
    }
}

#[cfg(test)]
#[path = "drive_health_tests.rs"]
mod tests;
