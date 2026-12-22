//! The commit sequence: persist, render a candidate, verify, install, reload.

use super::*;
use uq_core::qtstyle::QtStyle;
use uq_core::theme::Theme;

pub(crate) const USER_LUA_STUB: &str =
    "-- Your own Hyprland settings. uQ reads this file last and never rewrites it.\n";

/// With uQ's login screen installed, keep it in step with the desktop: `uqctl greeter sync-theme`
/// and `sync-clock` ask the root helper, which polkit lets an active local administrator do
/// without a prompt. Best effort and in the background; a theme the login screen doesn't ship
/// (your own) or a missing helper just leaves the login screen as it was.
fn sync_login(args: Vec<String>) {
    if !std::path::Path::new("/etc/uq/greeter.toml").is_file() {
        return;
    }
    let Ok(rt) = tokio::runtime::Handle::try_current() else {
        return;
    };
    rt.spawn(async move {
        let _ = tokio::process::Command::new("uqctl")
            .arg("greeter")
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(false)
            .status()
            .await;
    });
}

pub(crate) fn sync_login_theme(name: &str, variant: Variant) {
    let args = ["sync-theme", "--theme", name, "--variant", variant.as_str()];
    sync_login(args.map(String::from).to_vec());
}

/// The login screen's clock shows 12 or 24 hours as the desktop's does.
pub(crate) fn sync_login_clock(h24: bool) {
    let args = ["sync-clock", "--h24", if h24 { "true" } else { "false" }];
    sync_login(args.map(String::from).to_vec());
}

impl Desktop {
    /// After a `Change::Theme` commit, which announces only the theme: every section and the
    /// settings may have changed too.
    pub(crate) fn announce_all(&self) {
        for domain in SECTION_DOMAINS {
            if let Ok(json) = self.get_section(domain) {
                let _ = self.events.send(Event::SectionChanged {
                    domain: domain.to_string(),
                    json,
                });
            }
        }
        let _ = self.events.send(Event::SettingsChanged(Box::new(
            self.state.settings.clone(),
        )));
    }

    pub(crate) fn ensure_user_lua(&self) -> Result<(), DesktopError> {
        let p = &self.paths.user_lua;
        if p.exists() {
            return Ok(());
        }
        atomic_write(p, USER_LUA_STUB).map_err(io_err("creating user.lua"))
    }

    /// The one save point: write `state.toml`, adopt `next`, and record what changed. Journal and
    /// restore-point failures are logged and never fail the write.
    pub(crate) fn persist(&mut self, mut next: State, origin: Origin) -> Result<(), DesktopError> {
        // A Startup-page switch for a file of the user's own moves the file instead of
        // overriding it, so the app's own switch agrees (`files::apply_own_switches`).
        if next.autostart != self.state.autostart {
            let (_, failed) =
                crate::files::apply_own_switches(&self.paths.startup, &mut next.autostart);
            if let Some(m) = failed {
                tracing::warn!("[START-004] {m}");
            }
        }
        next.save(&self.paths.state_file)
            .map_err(io_err("saving state"))?;
        let old = std::mem::replace(&mut self.state, next);
        self.sync_files(&old);
        if old.settings.shell.clock_24h != self.state.settings.shell.clock_24h {
            sync_login_clock(self.state.settings.shell.clock_24h);
        }
        if old.settings.sounds != self.state.settings.sounds {
            self.sync_sounds();
        }
        // A schedule tick keeps the last entry ids, so it never moves the undo target.
        // A hotplug switch is automatic, like a schedule flip: never journalled, no restore point.
        if matches!(origin, Origin::Schedule | Origin::Hotplug) {
            return Ok(());
        }
        self.last_entry_ids.clear();
        let changes = diff(&old, &self.state, &uq_core::history::label);
        if changes.is_empty() {
            return Ok(());
        }
        let now = uq_core::clock::now_secs();
        let today = uq_core::clock::local(now).map(|t| t.date());
        let have_today = self
            .restore
            .last_auto(AutoReason::Daily)
            .is_some_and(|p| uq_core::clock::local(p.time).map(|t| t.date()) == today);
        if !have_today
            && let Err(e) = self.restore.save(
                &old,
                "Before today's changes",
                PointKind::Auto(AutoReason::Daily),
                now,
            )
        {
            tracing::warn!("[STATE-005] saving daily restore point: {e}");
        }
        let origin = origin.as_str();
        let entries: Vec<Entry> = changes
            .into_iter()
            .map(|c| Entry::new(now, origin.clone(), c.domain, c.summary, c.before, c.after))
            .collect();
        match self.journal.append(&entries) {
            Ok(()) => {
                self.last_entry_ids = entries.into_iter().map(|e| e.id).collect();
                let _ = self.events.send(Event::HistoryChanged);
            }
            Err(e) => tracing::warn!("[STATE-006] writing history: {e}"),
        }
        self.journal.prune(now);
        self.restore.prune();
        Ok(())
    }

    /// Validate, then write theme dir + generated.lua + state; then apply live and notify.
    pub(crate) async fn commit(
        &mut self,
        next: State,
        change: Change,
        origin: Origin,
    ) -> Result<(), DesktopError> {
        let c = self.render_candidate(&next).await?;
        self.install(c, next, change, origin).await
    }

    /// Render `next`, write the candidate `generated.lua` and have Hyprland verify it. The
    /// candidate stays on disk for `install`; a rejected one is removed.
    pub(crate) async fn render_candidate(&self, next: &State) -> Result<Candidate, DesktopError> {
        // The user's appearance overrides win over the theme's fonts, cursor, icons and accent.
        let theme = self.resolved_theme(next)?;
        let files = self.render_theme(&theme, next)?;
        // One read of the screens serves the main scale, the plan and the default monitor,
        // and only when one of them is in use (no read otherwise, as before).
        let monitors = &next.settings.monitors;
        let scaled = next.compat.sharp_x11 || next.compat.steam_scale;
        let live = if scaled
            || monitors.primary.is_some()
            || monitors.workspaces.strategy != Strategy::Off
        {
            self.live_outputs_for(next).await
        } else {
            None
        };
        let main_scale = live
            .as_deref()
            .filter(|_| scaled)
            .and_then(|l| plan::main_output(monitors, l))
            .map(|o| o.scale);
        let startup = StartupRender {
            screen_shader: self.filter_shader(next)?,
            monitors: live
                .as_deref()
                .map(|l| monitor_render(monitors, l))
                .unwrap_or_default(),
            ..startup_render(next, main_scale, self.dev_session)
        };
        let apps = self.app_extras_for(next);
        let generated = emit_generated_with_apps(
            &theme,
            &next.layouts,
            &next.rules,
            &apps,
            &next.keybinds,
            &next.settings,
            &startup,
        );

        self.ensure_user_lua()?;
        let path = self
            .paths
            .generated_lua
            .with_file_name("generated.lua.candidate");
        // The verify config sits beside the real hyprland.lua and mirrors the stub, so relative
        // requires in user.lua resolve exactly as they do in the session.
        let verify_main = self
            .paths
            .hypr_dir
            .join(format!(".uq-verify-{}.lua", std::process::id()));
        atomic_write(&path, &generated).map_err(io_err("writing candidate config"))?;
        let main_src = format!(
            "require({})\nrequire(\"./uq/generated.lua.candidate\")\nrequire(\"./uq/user.lua\")\n",
            lua_string(&self.paths.base_lua.to_string_lossy())
        );
        let verdict = match atomic_write(&verify_main, &main_src) {
            Ok(()) => self.comp.verify(&verify_main).await,
            Err(e) => Err(CompositorError::Io(e)),
        };
        let _ = std::fs::remove_file(&verify_main);
        match verdict {
            Ok(()) => {}
            Err(CompositorError::Rejected(msg)) => {
                let _ = std::fs::remove_file(&path);
                let _ = self.events.send(Event::ConfigError(msg.clone()));
                return Err(DesktopError::ConfigInvalid(msg));
            }
            Err(e) => {
                tracing::warn!("[HYPR-004] could not validate config ({e}); applying unvalidated")
            }
        }
        Ok(Candidate {
            files,
            generated,
            path,
            theme,
            main_scale,
            app_layouts: apps.layouts,
        })
    }

    /// The theme folder's files for `next`. tokens.json carries Reduce motion and Highlight
    /// changed settings, so uQ's native apps follow them too.
    fn render_theme(&self, theme: &Theme, next: &State) -> Result<RenderedFiles, DesktopError> {
        let ui = &next.settings.ui;
        let motion = Motion::new(ui.reduce_motion);
        let templates = &self.paths.templates_dir;
        render_with(theme, templates, motion, ui.highlight_changed)
            .map_err(|e| DesktopError::Io(e.to_string()))
    }

    /// Writes the theme folder again for `next`, when only tokens.json changes with it: Hyprland's
    /// config stays as it is, so nothing is verified or reloaded.
    pub(crate) fn write_theme(&self, next: &State) -> Result<(), DesktopError> {
        let files = self.render_theme(&self.resolved_theme(next)?, next)?;
        atomic_replace_dir(&self.paths.theme_dir, &files).map_err(io_err("writing theme files"))
    }

    /// The colour filter's shader (`a11y.color_filter`), written beside `generated.lua` before
    /// the config that names it is verified. `None` for no filter.
    fn filter_shader(&self, next: &State) -> Result<Option<PathBuf>, DesktopError> {
        let Some((name, src)) = uq_core::lua::shader_source(next.settings.a11y.color_filter) else {
            return Ok(None);
        };
        let path = self
            .paths
            .generated_lua
            .with_file_name("shaders")
            .join(format!("{name}.frag"));
        if std::fs::read_to_string(&path).ok().as_deref() != Some(src) {
            let dir = path.parent().expect("a file in shaders/");
            std::fs::create_dir_all(dir).map_err(io_err("making the colour filter folder"))?;
            atomic_write(&path, src).map_err(io_err("writing the colour filter"))?;
        }
        Ok(Some(path))
    }

    /// Pass `shell.terminal` on to KDE apps and xdg-terminal-exec (`uq_core::terminal_pref`).
    /// `previous` is the choice before this change; `None` re-applies the current one.
    pub(crate) fn sync_terminal(&self, previous: Option<&str>) {
        let chosen = self.state.settings.shell.terminal.as_deref();
        let previous = previous.or(chosen);
        let dirs = self.paths.startup.app_dirs();
        let kde_default = self.state.settings.appearance.theme_apps;
        if let Err(e) =
            uq_core::terminal_pref::apply(&self.paths, &dirs, chosen, previous, kde_default)
        {
            tracing::warn!("[THEME-003] terminal for other apps: {e}");
        }
    }

    /// Write a verified candidate (theme dir, `generated.lua`, state), then apply `change` live.
    pub(crate) async fn install(
        &mut self,
        c: Candidate,
        next: State,
        change: Change,
        origin: Origin,
    ) -> Result<(), DesktopError> {
        let theme = c.theme.clone();
        // The shell reads its icon theme only at start: note a change to restart it below.
        let shell_env = self.paths.theme_dir.join(uq_core::render::SHELL_ENV);
        let shell_env_changed = std::fs::read_to_string(&shell_env)
            .ok()
            .is_some_and(|old| c.files.0.get(Path::new(uq_core::render::SHELL_ENV)) != Some(&old));
        let committed = atomic_replace_dir(&self.paths.theme_dir, &c.files)
            .map_err(io_err("writing theme files"))
            .and_then(|()| {
                std::fs::rename(&c.path, &self.paths.generated_lua)
                    .map_err(io_err("installing generated.lua"))
            })
            .and_then(|()| {
                self.main_scale = c.main_scale;
                self.app_layouts = c.app_layouts.clone();
                self.persist(next, origin)
            });
        if let Err(e) = committed {
            let _ = std::fs::remove_file(&c.path);
            return Err(e);
        }
        // Every section is rendered into the config just installed, so no rejection is pending.
        self.last_rejected = None;
        // The boot splash shows the theme and the uQ wallpaper (`crate::splash`).
        crate::splash::sync(
            &theme.id,
            theme.variant.as_str(),
            &self.state.settings.wallpaper,
        );

        match change {
            Change::Quiet => {}
            Change::Layout(ws, layout) => {
                let _ = self.live(self.comp.eval(&emit_workspace_rule(&ws, layout)).await);
                let _ = self.events.send(Event::LayoutChanged {
                    workspace: ws,
                    layout,
                });
                // The Layouts page follows keybind changes through the section.
                if let Ok(v) = self.state.section("layouts") {
                    let _ = self.events.send(Event::SectionChanged {
                        domain: "layouts".to_string(),
                        json: v.to_string(),
                    });
                }
            }
            Change::Reload => {
                let _ = self.live(self.comp.reload().await);
                self.reapply_pending().await;
            }
            Change::Input => {
                let _ = self.live(self.comp.reload().await);
                self.reapply_pending().await;
                let _ = self.events.send(Event::SettingsChanged(Box::new(
                    self.state.settings.clone(),
                )));
            }
            Change::Theme => {
                // gsettings are desktop-wide: only touch them while a Hyprland session is live,
                // so a uqd left running never re-themes another desktop.
                let live = self.live(self.comp.reload().await);
                self.reapply_pending().await;
                if live {
                    if let Err(e) = self.sys.apply(&theme) {
                        tracing::warn!("[THEME-003] system settings: {e}");
                    }
                    self.sync_text_drawing();
                    // Every Qt and GTK app follows the theme without a manual step: create
                    // the per-app config files that are missing (never replacing one the user
                    // wrote), then write the look into them, with the Qt style chosen in
                    // Settings when it is installed.
                    let style = self.qt_style(&self.state.settings);
                    let theme_apps = self.state.settings.appearance.theme_apps;
                    if theme_apps {
                        self.theme_apps(&theme, style);
                    }
                    // Event sounds follow uQ's choice in every app (`sounds.rs`). After the app
                    // theming, so the copy of another app's kdeglobals is kept as they left it.
                    self.sync_sounds();
                    // KDE's and xdg-terminal-exec's terminal (Dolphin's "Open Terminal Here",
                    // GTK apps): the one chosen in Settings, else uQ's unless one is named.
                    self.sync_terminal(None);
                    // Dolphin set up for uQ: Plasma's own submenus hidden, no Konsole-less
                    // Terminal panel, a Screenshots place (`uq_core::dolphin`).
                    if let Err(e) = uq_core::dolphin::apply(&self.paths, theme_apps) {
                        tracing::warn!("[THEME-003] Dolphin's menu: {e}");
                    }
                    let cursor = self
                        .comp
                        .set_cursor(&theme.icons.cursor_theme, theme.icons.cursor_size)
                        .await;
                    self.live(cursor);
                    if shell_env_changed && let Err(e) = self.sys.restart_shell() {
                        tracing::warn!("[THEME-006] restarting the shell for its new icons: {e}");
                    }
                }
                sync_login_theme(&theme.id, theme.variant);
                let _ = self.events.send(Event::ThemeChanged {
                    name: theme.id.clone(),
                    variant: theme.variant,
                    tokens_path: self.paths.theme_dir.join("tokens.json"),
                });
            }
        }
        Ok(())
    }

    /// The Qt style other apps get with `settings` ([`QtStyle::resolve`]).
    pub(crate) fn qt_style(&self, settings: &uq_core::settings::Settings) -> QtStyle {
        QtStyle::resolve(&settings.appearance, &self.uq_style_plugin)
    }

    /// Report the outcome of a live-apply call; the change is already persisted either way.
    /// Returns whether a live Hyprland answered.
    /// Other apps' look ("Theme other apps"): create the per-app config files that are missing,
    /// put uQ's keys back into those another app rewrote (keeping a copy), then write the theme's
    /// colours, icons, fonts and `style` into them.
    pub(crate) fn theme_apps(&self, theme: &uq_core::theme::Theme, style: QtStyle) {
        if let Err(e) = uq_core::stub::install_consumers(&self.paths, style) {
            tracing::warn!("[THEME-003] app theme files: {e}");
        }
        match uq_core::stub::retire_kvantum(&self.paths) {
            Ok(changed) => {
                for f in changed {
                    tracing::info!("{} was uQ's Kvantum setup; took it back out", f.display());
                }
            }
            Err(e) => tracing::warn!("[THEME-003] Kvantum's config: {e}"),
        }
        match uq_core::reclaim::reclaim(&self.paths, style) {
            Ok(changed) => {
                for f in changed {
                    tracing::info!("{} had lost uQ's theme; put it back", f.display());
                }
            }
            Err(e) => tracing::warn!("[THEME-003] app theme files: {e}"),
        }
        // Qt's icons, fonts and palette marker, in a qt6ct.conf uQ wrote.
        if let Err(e) = uq_core::qt6ct::sync(&self.paths, theme) {
            tracing::warn!("[THEME-003] qt6ct look: {e}");
        }
        // KDE apps (Dolphin, Kirigami) read colours, icons, style and fonts from
        // kdeglobals through the `kde` platform theme.
        let look = uq_core::kdeglobals::Look {
            icons: &theme.icons.theme,
            ui_font: &theme.fonts.ui,
            mono_font: &theme.fonts.mono,
            size: theme.fonts.size,
            style: style.name(),
            rendering: self.state.settings.appearance.font_rendering(),
        };
        match uq_core::kdeglobals::sync_look(&self.paths, &look, true) {
            // Open KDE/Qt windows reload kdeglobals only when told to.
            Ok(true) => {
                if let Err(e) = self.sys.notify_kde_apps() {
                    tracing::warn!("[THEME-003] telling KDE apps about the new look: {e}");
                }
            }
            Ok(false) => {}
            Err(e) => tracing::warn!("[THEME-003] kdeglobals look: {e}"),
        }
        // Flatpak apps: read-only access to the theme files, so they follow too.
        if let Err(e) = uq_core::flatpak::sync(&self.paths) {
            tracing::warn!("[THEME-003] flatpak override: {e}");
        }
    }

    pub(crate) fn live(&self, res: Result<(), CompositorError>) -> bool {
        match res {
            Ok(()) => true,
            Err(CompositorError::NotRunning) => {
                tracing::warn!("[HYPR-002] Hyprland not running; change saved for next start");
                false
            }
            Err(CompositorError::Rejected(msg)) => {
                tracing::warn!("[HYPR-001] Hyprland rejected live change: {msg}");
                let _ = self.events.send(Event::ConfigError(msg));
                true
            }
            Err(e) => {
                tracing::warn!("[HYPR-003] Hyprland: {e}");
                false
            }
        }
    }
}
