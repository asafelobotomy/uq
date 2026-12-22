//! Apps installed more than once (uq_core::dupe_apps): a while after login, and whenever an app
//! is installed or removed, uqd looks for apps installed from two stacks and says so once per
//! group in a notification that points to Settings › Problems. A group the person set aside
//! there, or one already announced, stays quiet; a group that goes away and comes back is new.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use uq_core::dupe_apps::{self, Group, Record, Sources, Stack};
use uq_core::integration::watch::watch_dirs_flat;
use uq_core::paths::Paths;

use crate::notify::{Note, Notifier};

/// The first look waits until login is over: nothing here is urgent.
pub const START_DELAY: Duration = Duration::from_secs(90);
/// An install writes many files; wait for the quiet after it.
const SETTLE: Duration = Duration::from_secs(10);
/// The most groups announced by name in one pass; the rest share one notification.
pub const ANNOUNCE_MAX: usize = 2;

/// "the Flatpak", "the package from the AUR".
fn the(s: Stack) -> String {
    format!("the {}", s.label())
}

fn article(s: Stack) -> &'static str {
    match s {
        Stack::Repo => "a package from the repos",
        Stack::Aur => "a package from the AUR",
        Stack::Flatpak => "a Flatpak",
        Stack::Snap => "a Snap",
        Stack::AppImage => "an AppImage",
        Stack::Container => "an app in a container",
    }
}

/// "a Flatpak and an AppImage", "a Snap, a Flatpak and an AppImage".
fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What the notification for `g` says.
pub fn notice(g: &Group) -> (String, String) {
    let times = match g.copies.len() {
        2 => "twice".to_string(),
        n => format!("{n} times"),
    };
    let kinds: Vec<&str> = g.copies.iter().map(|c| article(c.install.stack)).collect();
    let best = &g.copies[0];
    (
        format!("{} is installed {times}", g.name),
        format!(
            "As {}. Keep {}: Settings › Problems says why and can remove the others.",
            and_list(&kinds),
            the(best.install.stack)
        ),
    )
}

/// The groups to announce now: not set aside, not announced before.
pub fn to_announce<'a>(groups: &'a [Group], rec: &Record) -> Vec<&'a Group> {
    groups
        .iter()
        .filter(|g| !rec.ignored.contains(&g.sig) && !rec.announced.contains(&g.sig))
        .collect()
}

/// Look once, announce what's new and remember it.
pub async fn pass(src: Sources, state_dir: &Path, notifier: &dyn Notifier) {
    let groups = tokio::task::spawn_blocking(move || dupe_apps::scan(&src))
        .await
        .unwrap_or_default();
    let mut rec = Record::load(state_dir);
    let new: Vec<Group> = to_announce(&groups, &rec).into_iter().cloned().collect();
    // Forget groups that are gone, so one that comes back is announced again.
    let present: Vec<&str> = groups.iter().map(|g| g.sig.as_str()).collect();
    let before = rec.announced.len();
    rec.announced.retain(|s| present.contains(&s.as_str()));
    if new.is_empty() && rec.announced.len() == before {
        return;
    }
    rec.announced.extend(new.iter().map(|g| g.sig.clone()));
    if let Err(e) = rec.save(state_dir) {
        tracing::warn!(
            "[DUPE-001] saving which duplicate apps were announced: {e}; they may be announced again"
        );
    }
    for g in new.iter().take(ANNOUNCE_MAX) {
        let (summary, body) = notice(g);
        notifier.tell(Note::problem(summary, body)).await;
    }
    if new.len() > ANNOUNCE_MAX {
        let more = new.len() - ANNOUNCE_MAX;
        notifier
            .tell(Note::problem(
                format!("{more} more apps are installed more than once"),
                "Settings › Problems lists them, with the copy worth keeping.",
            ))
            .await;
    }
}

fn state_dir(paths: &Paths) -> PathBuf {
    paths
        .state_file
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Look after login, then after every install or removal, until uqd stops.
pub async fn run(notifier: Arc<dyn Notifier>, paths: Paths) {
    tokio::time::sleep(START_DELAY).await;
    let dir = state_dir(&paths);
    // Only folders that exist: a missing one would be replaced by its parent, and the home
    // folder changes all the time. A folder made later is seen at the next start.
    let dirs: Vec<PathBuf> = Sources::from_env()
        .watched()
        .into_iter()
        .filter(|d| d.is_dir())
        .collect();
    let rx = watch_dirs_flat(dirs, SETTLE);
    pass(Sources::from_env(), &dir, &*notifier).await;
    let mut rx = match rx {
        Ok(rx) => rx,
        Err(e) => {
            tracing::warn!(
                "[WATCH-001] watching app folders for duplicate apps: {e}; they show at the next start"
            );
            return;
        }
    };
    while rx.recv().await.is_some() {
        pass(Sources::from_env(), &dir, &*notifier).await;
    }
}

#[cfg(test)]
#[path = "dupe_apps_tests.rs"]
mod tests;
