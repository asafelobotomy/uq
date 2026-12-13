//! Environment variables, Apps and scaling, and startup apps in uqd: the explain hooks, the
//! `compat` pre-check, the main screen's scale, the children's environment and the file sync.
//! Writes go through `SetSection`, which `commit_section` renders (`env`, `compat`) or just
//! saves (`autostart`); `persist` then calls [`Desktop::sync_files`].

use crate::files::{self, MarkerKind};
use crate::service::{Desktop, DesktopError};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use uq_core::autostart::Added;
use uq_core::autostart::scan::{Plan, Resolved, known_ids, read_capped, resolve};
use uq_core::desktop_entry::{find_in_dirs, read_entry, valid_desktop_id, valid_override_source};
use uq_core::env::{environment_d_lines, session_env};
use uq_core::profile;
use uq_core::settings::{LiveOutput, parse_live, plan};
use uq_core::startup_explain::{
    BrowserFile, OverrideState, default_when_off, explain_autostart, explain_compat_extra,
    explain_env,
};
use uq_core::state::State;

const OWN_FILE: &str = "You already have your own copy of this app's file, so uQ won't replace it.";
const NO_SOURCE: &str = "uQ can't find this app's file.";
const DEV_SESSION: &str = "Not available in a test session";

impl Desktop {
    /// Mark this uqd as running in a `uq-dev session` (`UQ_DEV_SESSION`, R20): `hl.env` doesn't
    /// export, and launcher-file overrides are refused and never written or deleted.
    pub fn with_dev_session(mut self, on: bool) -> Self {
        self.dev_session = on;
        self
    }

    /// The variables an autostarted app gets on top of uqd's own (F19): the theme's cursor
    /// lines, as `generated.lua` renders them, then the session variables.
    pub(crate) fn child_env(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Some(t) = self.themes.get(&self.state.theme, self.state.variant) {
            let t = t.with_appearance(&self.state.settings.appearance);
            let size = t.icons.cursor_size.to_string();
            out.push(("XCURSOR_THEME".to_string(), t.icons.cursor_theme.clone()));
            out.push(("XCURSOR_SIZE".to_string(), size.clone()));
            out.push(("HYPRCURSOR_SIZE".to_string(), size));
        }
        out.extend(session_env(
            &self.state.env,
            &self.state.compat,
            self.main_scale,
        ));
        out
    }

    /// The run plan and the page's rows for startup apps, with the variables an autostarted
    /// app gets on top of uqd's own (F19). Reads the folders, so the runner calls it once, under
    /// the desktop lock, and drops the lock before running anything. A run's working directory
    /// is its absolute, existing `Path=`, else the home folder.
    pub(crate) fn autostart_plan(&self) -> (Vec<Resolved>, Vec<(String, String)>) {
        let paths = &self.paths.startup;
        let found = files::found_with_aside(paths);
        let app_dirs = paths.app_dirs();
        let apps = |id: &str| -> Option<(PathBuf, String)> {
            if !valid_desktop_id(id) {
                return None;
            }
            let found = find_in_dirs(&app_dirs, id, read_capped)?;
            Some(self.follow_override(id, found))
        };
        let mut plan = resolve(
            &found,
            &self.state.autostart,
            &self.state.compat,
            &apps,
            &program_exists,
        );
        for e in &mut plan {
            if let Plan::Run { cwd, .. } = &mut e.plan {
                let dir = cwd.take().filter(|p| p.is_dir());
                *cwd = Some(dir.unwrap_or_else(|| paths.home.clone()));
            }
        }
        (plan, self.child_env())
    }

    /// The file an added app runs from, as the bridge's launch picks it (R19, F20): a marked
    /// override (which already carries its fix) is swapped for its own `X-uQ-Source` when the
    /// app has a fix and that source is valid and unmarked; otherwise it is kept, and the scan
    /// runs it as written, without the fix again.
    pub(crate) fn follow_override(&self, id: &str, found: (PathBuf, String)) -> (PathBuf, String) {
        let e = read_entry(&found.1);
        if !e.uq_override || self.state.compat.fix_for(id).is_none() {
            return found;
        }
        let paths = &self.paths.startup;
        let home = paths.data_home.join("applications");
        let system: Vec<PathBuf> = paths
            .data_dirs
            .iter()
            .map(|d| d.join("applications"))
            .collect();
        e.uq_source
            .as_deref()
            .and_then(|s| valid_override_source(Some(&home), &system, id, s))
            .and_then(|p| read_capped(&p).map(|t| (p, t)))
            .filter(|(_, t)| !read_entry(t).uq_override)
            .unwrap_or(found)
    }

    /// Every startup id on this computer for `state`: found in the folders (F14's bounded
    /// read, under the lock) or added. A profile's other ids are left out.
    pub(crate) fn startup_known(&self, state: &State) -> BTreeSet<String> {
        let paths = &self.paths.startup;
        let found = files::found_with_aside(paths);
        known_ids(&found, &state.autostart)
    }

    /// The argv of each added command, by id, for `ListAutostart`.
    pub(crate) fn autostart_commands(&self) -> BTreeMap<String, Vec<String>> {
        self.state
            .autostart
            .added
            .iter()
            .filter_map(|a| match a {
                Added::Command { id, argv, .. } => Some((id.clone(), argv.clone())),
                Added::App { .. } => None,
            })
            .collect()
    }

    /// Hyprland's outputs for `next` from one `monitors all` read, with `next`'s stored
    /// display config (position, scale, on/off) laid over them so a stored value wins before
    /// it is live. The main scale, the workspace plan and the default monitor all come from it
    /// (R15). `None` without Hyprland.
    pub(crate) async fn live_outputs_for(&self, next: &State) -> Option<Vec<LiveOutput>> {
        let live = parse_live(&self.comp.monitors().await.ok()?);
        Some(plan::overlay(&live, &next.settings.monitors))
    }

    /// Refuse turning a fix's "Also when started elsewhere" on when its override can't be
    /// written (F3): a file of the user's own is there, the app has no launcher file, or this
    /// is a dev session. Only fixes whose `elsewhere` turns on in this write are checked.
    pub(crate) fn check_compat_files(&self, next: &State) -> Result<(), DesktopError> {
        let paths = &self.paths.startup;
        let refuse = |m: &str| Err(DesktopError::InvalidSetting(m.to_string()));
        for fix in next.compat.apps.iter().filter(|f| f.elsewhere) {
            if self
                .state
                .compat
                .fix_for(&fix.id)
                .is_some_and(|o| o.elsewhere)
            {
                continue;
            }
            if self.dev_session {
                return refuse(DEV_SESSION);
            }
            let Some(target) = files::override_target(paths, &fix.id) else {
                return refuse(NO_SOURCE);
            };
            if files::present(&target) && !files::is_ours(&target, MarkerKind::Override) {
                return refuse(OWN_FILE);
            }
            if files::override_source(paths, &fix.id).is_none() {
                return refuse(NO_SOURCE);
            }
        }
        Ok(())
    }

    /// Bring the files outside uqd's state in line with the state just adopted, running each
    /// part whose inputs changed since `old`. Failures are recorded for Explain and logged;
    /// they never fail the write. (The main scale feeds no file: F18 keeps the scale lines out
    /// of `environment.d`, and an override's scale is the fix's own.)
    pub(crate) fn sync_files(&mut self, old: &State) {
        let (env, compat, autostart) = (
            old.env != self.state.env,
            old.compat != self.state.compat,
            old.autostart != self.state.autostart,
        );
        if env || compat {
            self.sync_env_file();
        }
        if compat {
            self.sync_flag_files();
            let gone: Vec<String> = old
                .compat
                .apps
                .iter()
                .filter(|f| self.state.compat.fix_for(&f.id).is_none())
                .map(|f| f.id.clone())
                .collect();
            self.sync_override_files(&gone);
        }
        if autostart {
            self.sync_autostart_copies();
        }
        // A new terminal on Default apps holds in KDE and GTK apps too, at once.
        if old.settings.shell.terminal != self.state.settings.shell.terminal {
            self.sync_terminal(old.settings.shell.terminal.as_deref());
        }
    }

    /// Every part of the sync, at startup. Overrides of uQ's whose fix went away while uqd
    /// wasn't running are removed too.
    pub(crate) fn sync_all_files(&mut self) {
        self.sync_env_file();
        self.sync_flag_files();
        let gone: Vec<String> = if self.dev_session {
            Vec::new()
        } else {
            files::marked_overrides(&self.paths.startup)
                .into_iter()
                .filter(|id| self.state.compat.fix_for(id).is_none())
                .collect()
        };
        self.sync_override_files(&gone);
        self.sync_autostart_copies();
    }

    /// Whether the last sync left a failure behind (a file that couldn't be written or an
    /// override that couldn't be made), which `refresh_files` should try again.
    pub fn files_failing(&self) -> bool {
        let f = &self.files;
        f.env_file.is_some()
            || f.autostart.is_some()
            || f.browsers
                .iter()
                .any(|(_, b)| matches!(b, BrowserFile::Error(_)))
            || f.overrides
                .values()
                .any(|o| matches!(o, OverrideState::Error(_)))
    }

    /// The folders whose changes `refresh_files` and `refresh_themes` follow, as
    /// `(with_subdirs, flat)`. With sub-directories: the applications folders (launcher files,
    /// installed browsers) and the user's themes. Flat: the autostart folders, the session
    /// variables folder and `$XDG_CONFIG_HOME` itself (the browsers' flags files live there,
    /// beside the busy per-app folders that must not be watched).
    pub fn watched_dirs(&self) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let st = &self.paths.startup;
        let mut nested = st.app_dirs();
        nested.push(self.paths.user_themes_dir.clone());
        let mut flat = vec![st.config_home.clone(), st.config_home.join("environment.d")];
        flat.push(st.user_autostart());
        flat.extend(st.system_autostart());
        (nested, flat)
    }

    /// The check after a change in `watched_dirs`, or a minute after a failure (R15, R18, F37):
    /// overrides follow their source files, a browser installed since gets its flags file, and
    /// the session variables file and the hidden autostart copies are brought in line again, so
    /// a failed write is retried and a change in the folders alone is picked up. A file that
    /// already says the same isn't rewritten, and a failure that persists is logged once.
    pub fn refresh_files(&mut self) {
        self.sync_override_files(&[]);
        self.sync_flag_files();
        self.sync_env_file();
        self.sync_autostart_copies();
    }

    fn sync_env_file(&mut self) {
        let lines = environment_d_lines(&self.state.env, &self.state.compat);
        let now = files::write_environment_d(&self.paths.startup, &lines)
            .err()
            .map(|e| format!("uQ couldn't write the session variables file: {e}"));
        if let Some(m) = new_failure(&self.files.env_file, &now) {
            tracing::warn!("[START-004] {m}");
        }
        self.files.env_file = now;
    }

    fn sync_flag_files(&mut self) {
        let app_dirs = self.paths.startup.app_dirs();
        let installed = |id: &str| app_dirs.iter().any(|d| d.join(id).is_file());
        let report = files::sync_flags(&self.paths.startup, &self.state.compat, &installed);
        for (name, f) in &report {
            if let BrowserFile::Error(m) = f {
                tracing::warn!("[START-004] {name} flags file: {m}");
            }
        }
        self.files.browsers = report;
    }

    fn sync_override_files(&mut self, gone: &[String]) {
        let paths = &self.paths.startup;
        for (id, e) in
            files::remove_overrides(paths, gone.iter().map(String::as_str), self.dev_session)
        {
            tracing::warn!("[START-004] removing the launcher file for {id}: {e}");
        }
        let report = files::sync_overrides(paths, &self.state.compat, self.dev_session);
        for (id, s) in &report {
            if let OverrideState::Error(m) = s {
                tracing::warn!("[START-004] launcher file for {id}: {m}");
            }
        }
        self.files.overrides = report;
    }

    fn sync_autostart_copies(&mut self) {
        self.settle_own_switches();
        let paths = &self.paths.startup;
        let found = files::found_with_aside(paths);
        let now = files::sync_hidden_copies(paths, &found, &self.state.autostart);
        if let Some(m) = new_failure(&self.files.autostart, &now) {
            tracing::warn!("[START-004] {m}");
        }
        self.files.autostart = now;
    }

    /// Startup-page switches for files of the user's own that are still waiting (a move that
    /// failed, or a state from before uQ moved such files), and set-aside copies an app's newer
    /// file replaced. The state is saved quietly when a choice is settled.
    fn settle_own_switches(&mut self) {
        let mut autostart = self.state.autostart.clone();
        let (changed, failed) = files::apply_own_switches(&self.paths.startup, &mut autostart);
        if let Some(m) = &failed {
            tracing::warn!("[START-004] {m}");
        }
        if changed {
            let mut next = self.state.clone();
            next.autostart = autostart;
            match next.save(&self.paths.state_file) {
                Ok(()) => self.state = next,
                Err(e) => tracing::warn!("[START-004] saving the startup choices: {e}"),
            }
        }
    }

    /// `Explain` for `env`, `compat` and `autostart`. For `compat`, `generic` holds the
    /// generic option rows (`sharp_x11`); the other rows come from the core functions.
    pub(crate) fn explain_startup(&self, domain: &str, generic: Value) -> Value {
        let text = self.read_user_lua();
        let path = self.paths.user_lua.to_string_lossy();
        let rejected = self
            .last_rejected
            .as_ref()
            .filter(|(d, _)| d == domain)
            .map(|(_, m)| m.as_str());
        let st = &self.state;
        let mut rows = match domain {
            "env" => explain_env(st, text.as_deref(), rejected, &self.files, &path),
            "compat" => {
                let mut rows = generic;
                default_when_off(&mut rows, st);
                let extra = explain_compat_extra(st, text.as_deref(), rejected, &self.files, &path);
                if let (Value::Object(rows), Value::Object(extra)) = (&mut rows, extra) {
                    rows.extend(extra);
                }
                rows
            }
            _ => explain_autostart(st, &self.files),
        };
        if let Some(a) = &self.active {
            profile::mark_startup(&mut rows, domain, st, a);
        }
        rows
    }
}

/// The failure to log: `now`, unless it is the one already reported (`before`), so a failure
/// that lasts across 60 s checks reaches the journal once.
fn new_failure<'a>(before: &Option<String>, now: &'a Option<String>) -> Option<&'a str> {
    now.as_deref().filter(|m| before.as_deref() != Some(*m))
}

/// `TryExec`: an absolute path to a file, or a file of that name in an absolute entry of uqd's
/// own `PATH`.
pub(crate) fn program_exists(name: &str) -> bool {
    if name.contains('/') {
        return Path::new(name).is_absolute() && Path::new(name).is_file();
    }
    std::env::var_os("PATH").is_some_and(|p| {
        std::env::split_paths(&p)
            .filter(|d| d.is_absolute())
            .any(|d| d.join(name).is_file())
    })
}

#[cfg(test)]
mod tests;
