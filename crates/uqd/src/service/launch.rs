//! Launch counts: how often each app is started, saved now and then.

use super::*;

/// Launch counts stop here per app.
pub(crate) const MAX_LAUNCH_COUNT: u32 = 10_000;

/// Distinct apps tracked; further new ids are ignored.
pub(crate) const MAX_LAUNCH_IDS: usize = 2048;

/// Launch counts hit the disk at most this often.
pub(crate) const LAUNCH_SAVE_INTERVAL: Duration = Duration::from_secs(30);

/// How long a failed launch-count write waits before it is tried again.
pub(crate) const LAUNCH_RETRY: Duration = Duration::from_secs(60);

/// Whether `<id>` (or `<id>.desktop`) exists under an `applications/` folder of `data_dirs`,
/// directly or in a subfolder (the id `kde4-foo` is the file `kde4/foo.desktop`).
pub fn desktop_file_installed(id: &str, data_dirs: &[PathBuf]) -> bool {
    if !valid_pinned_id(id) {
        return false;
    }
    let apps: Vec<PathBuf> = data_dirs.iter().map(|d| d.join("applications")).collect();
    if uq_core::desktop_entry::find_in_dirs(&apps, id, |p| p.is_file().then_some(())).is_some() {
        return true;
    }
    let key = count_key(id);
    key.match_indices('-').any(|(i, _)| {
        let sub = format!("{}/{}.desktop", &key[..i], &key[i + 1..]);
        apps.iter().any(|a| a.join(&sub).is_file())
    })
}

/// `$XDG_DATA_HOME` (default `~/.local/share`) followed by `$XDG_DATA_DIRS`
/// (default `/usr/local/share:/usr/share`).
pub fn xdg_data_dirs() -> Vec<PathBuf> {
    xdg_data_dirs_from(|k| std::env::var(k).ok())
}

/// [`xdg_data_dirs`] from an environment lookup. Flatpak's export folders are added when the
/// list lacks them: a systemd user unit may not see the session's `XDG_DATA_DIRS`, and the
/// startup prune would then drop every Flatpak app's count.
pub fn xdg_data_dirs_from(get: impl Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let var = |k: &str| get(k).filter(|v| !v.is_empty());
    let mut dirs = Vec::new();
    let home = var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    dirs.extend(home.clone());
    let rest = var("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    dirs.extend(rest.split(':').filter(|p| !p.is_empty()).map(PathBuf::from));
    let flatpak = home
        .map(|h| h.join("flatpak/exports/share"))
        .into_iter()
        .chain([PathBuf::from("/var/lib/flatpak/exports/share")]);
    for d in flatpak {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs
}

/// The key an app's launches are counted under: its desktop id without `.desktop`, which is how
/// the launcher looks a count up. `uqctl launch name.desktop` (Settings pages' "Open" buttons)
/// and the shell's own launches (`name`) then add to the same count.
pub(crate) fn count_key(id: &str) -> &str {
    id.strip_suffix(".desktop").unwrap_or(id)
}

impl Desktop {
    pub fn get_launch_counts(&self) -> BTreeMap<String, u32> {
        self.state.launch_counts.clone()
    }

    /// How many times launch counts have been written (for throttle tests).
    pub fn launch_saves(&self) -> u32 {
        self.launch_saves
    }

    pub fn record_launch(&mut self, id: &str) {
        self.record_launch_at(id, Instant::now());
    }

    /// Count a launch. Memory and subscribers update at once; the disk write is throttled.
    pub fn record_launch_at(&mut self, id: &str, now: Instant) {
        if !self.state.settings.privacy.record_launches || !valid_pinned_id(id) {
            return;
        }
        let id = count_key(id);
        let counts = &mut self.state.launch_counts;
        if !counts.contains_key(id) && counts.len() >= MAX_LAUNCH_IDS {
            return;
        }
        let n = counts.entry(id.to_string()).or_insert(0);
        if *n >= MAX_LAUNCH_COUNT {
            return;
        }
        *n += 1;
        self.launch_dirty = true;
        self.flush_launch_counts_at(now);
        let _ = self
            .events
            .send(Event::LaunchCountsChanged(self.state.launch_counts.clone()));
    }

    /// Write dirty launch counts if the last write is at least 30 s old (and a failed write at
    /// least 60 s). Called when `launch_flush_due` comes.
    pub fn flush_launch_counts_at(&mut self, now: Instant) {
        if self.launch_flush_due(now).is_none_or(|due| now < due) {
            return;
        }
        self.save_launch_counts(now);
    }

    /// When dirty launch counts may next be written (`now` if they may be now); `None` while
    /// there is nothing to write.
    pub fn launch_flush_due(&self, now: Instant) -> Option<Instant> {
        if !self.launch_dirty {
            return None;
        }
        let after_save = self.last_launch_save.map(|t| t + LAUNCH_SAVE_INTERVAL);
        Some(after_save.max(self.launch_retry_at).unwrap_or(now))
    }

    pub fn flush_launch_counts(&mut self) {
        self.flush_launch_counts_at(Instant::now());
    }

    /// Writes `state.toml` outside `persist` on purpose: launch counts are never journalled.
    pub(crate) fn save_launch_counts(&mut self, now: Instant) {
        match self.state.save(&self.paths.state_file) {
            Ok(()) => {
                self.launch_dirty = false;
                self.last_launch_save = Some(now);
                self.launch_retry_at = None;
                self.launch_saves += 1;
            }
            Err(e) => {
                // Stay dirty; tried again after LAUNCH_RETRY.
                tracing::warn!("[STATE-007] saving launch counts: {e}");
                self.launch_retry_at = Some(now + LAUNCH_RETRY);
            }
        }
    }

    pub fn clear_launch_counts(&mut self) {
        self.state.launch_counts.clear();
        // Mark dirty before the write so a failure is retried (save only clears dirty on success).
        self.launch_dirty = true;
        self.save_launch_counts(Instant::now());
        let _ = self
            .events
            .send(Event::LaunchCountsChanged(BTreeMap::new()));
    }

    /// Drop counts for apps that are no longer installed (or whose id is invalid), fold counts
    /// an earlier uQ kept under `<id>.desktop` into `<id>` ([`count_key`]), cap each count and
    /// keep the [`MAX_LAUNCH_IDS`] most-launched apps. Run at startup, so a hand-edited
    /// `state.toml` is held to the same limits as `RecordLaunch`.
    pub fn prune_launch_counts(&mut self, installed: &dyn Fn(&str) -> bool) {
        let before = self.state.launch_counts.clone();
        let mut merged: BTreeMap<String, u32> = BTreeMap::new();
        for (id, n) in &before {
            if valid_pinned_id(id) && installed(id) {
                let total = merged.entry(count_key(id).to_string()).or_insert(0);
                *total = total.saturating_add(*n).min(MAX_LAUNCH_COUNT);
            }
        }
        if merged.len() > MAX_LAUNCH_IDS {
            let mut by_count: Vec<(String, u32)> = merged.into_iter().collect();
            by_count.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            by_count.truncate(MAX_LAUNCH_IDS);
            merged = by_count.into_iter().collect();
        }
        self.state.launch_counts = merged;
        if self.state.launch_counts != before {
            self.launch_dirty = true;
            self.save_launch_counts(Instant::now());
            let _ = self
                .events
                .send(Event::LaunchCountsChanged(self.state.launch_counts.clone()));
        }
    }
}
