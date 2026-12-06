//! The guard's loop: Hyprland's lock state, logind, and the periodic check.

use super::*;

/// The commands the guard runs. `UQ_LOCK_GUARD_START` and `UQ_LOCK_GUARD_ACTIVE` replace them for
/// the live check (scripts/lock/driver.py) only: each names a program run with no arguments.
struct Commands {
    start: Vec<String>,
    active: Vec<String>,
}

impl Commands {
    fn from_env() -> Commands {
        let one = |k: &str| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.is_empty())
                .map(|v| vec![v])
        };
        Commands {
            start: one("UQ_LOCK_GUARD_START").unwrap_or_else(|| {
                [
                    "systemctl",
                    "--user",
                    "start",
                    "--no-block",
                    "uq-lock.service",
                ]
                .map(String::from)
                .to_vec()
            }),
            active: one("UQ_LOCK_GUARD_ACTIVE").unwrap_or_else(|| {
                [
                    "systemctl",
                    "--user",
                    "is-active",
                    "--quiet",
                    "uq-lock.service",
                ]
                .map(String::from)
                .to_vec()
            }),
        }
    }

    fn command(argv: &[String]) -> tokio::process::Command {
        let mut c = tokio::process::Command::new(&argv[0]);
        c.args(&argv[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        c
    }

    async fn start_lock(&self) {
        match Self::command(&self.start).status().await {
            Ok(s) if s.success() => {}
            Ok(s) => eprintln!("uqctl lock-guard: [LOCK-001] starting the lock failed: {s}"),
            Err(e) => eprintln!("uqctl lock-guard: [LOCK-001] starting the lock failed: {e}"),
        }
    }

    async fn unit_active(&self) -> bool {
        Self::command(&self.active)
            .stderr(Stdio::null())
            .status()
            .await
            .is_ok_and(|s| s.success())
    }
}

/// The compositor to watch: the user manager's `WAYLAND_DISPLAY` (updated by each new Hyprland),
/// else our own.
async fn current_display() -> Option<OsString> {
    let out = tokio::process::Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await;
    if let Ok(o) = out
        && o.status.success()
        && let Some(d) = display_from_env_dump(&String::from_utf8_lossy(&o.stdout))
    {
        return Some(d);
    }
    std::env::var_os("WAYLAND_DISPLAY").filter(|d| !d.is_empty())
}

/// Forward Hyprland's lock states to `tx` for as long as the guard runs, reconnecting whenever the
/// compositor goes away (`Locked(None)` is sent then).
async fn watch_compositor(tx: mpsc::UnboundedSender<Event>, stop: CancellationToken) {
    let mut attempt = 0u32;
    loop {
        let display = current_display().await;
        let mut rx = locknotify::spawn(display);
        let mut got_any = false;
        loop {
            tokio::select! {
                _ = stop.cancelled() => return,
                s = rx.recv() => match s {
                    Some(locked) => {
                        got_any = true;
                        attempt = 0;
                        if tx.send(Event::Locked(Some(locked))).is_err() {
                            return;
                        }
                    }
                    None => break,
                }
            }
        }
        if got_any && tx.send(Event::Locked(None)).is_err() {
            return;
        }
        tokio::select! {
            _ = stop.cancelled() => return,
            _ = tokio::time::sleep(reconnect_delay(attempt)) => {}
        }
        attempt = attempt.saturating_add(1);
    }
}

/// logind's events, as guard events.
async fn watch_logind(mut rx: mpsc::Receiver<Outbound>, tx: mpsc::UnboundedSender<Event>) {
    while let Some(out) = rx.recv().await {
        let Outbound::Event { event, data } = out else {
            continue;
        };
        let ev = match event.as_str() {
            "PrepareForSleep" => Event::Sleep(data["sleeping"].as_bool().unwrap_or(false)),
            "LockRequested" => Event::LockRequested,
            _ => continue,
        };
        if tx.send(ev).is_err() {
            return;
        }
    }
}

pub async fn main() -> ExitCode {
    let stop = CancellationToken::new();
    let cmds = Commands::from_env();
    let (tx, mut rx) = mpsc::unbounded_channel();

    tokio::spawn(watch_compositor(tx.clone(), stop.clone()));

    let (out_tx, out_rx) = mpsc::channel(16);
    let logind = Logind::new(out_tx);
    tokio::spawn(logind.clone().connect_and_run(None, stop.clone()));
    tokio::spawn(watch_logind(out_rx, tx.clone()));

    let mut guard = Guard::default();
    let mut check = tokio::time::interval(CHECK_EVERY);
    check.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut term = match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("uqctl lock-guard: no SIGTERM handler: {e}");
            return ExitCode::FAILURE;
        }
    };
    loop {
        let ev = tokio::select! {
            _ = term.recv() => break,
            _ = tokio::signal::ctrl_c() => break,
            ev = rx.recv() => match ev { Some(ev) => ev, None => break },
            _ = check.tick() => {
                if guard.locked != Some(true) {
                    continue;
                }
                Event::Check { unit_active: cmds.unit_active().await }
            }
        };
        for action in guard.step(ev) {
            match action {
                Action::StartLock => {
                    eprintln!("uqctl lock-guard: starting the lock ({ev:?})");
                    cmds.start_lock().await;
                }
                Action::SleepReadySoon => {
                    let l = logind.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(SETTLE).await;
                        l.sleep_lock_ready();
                    });
                }
            }
        }
    }
    stop.cancel();
    ExitCode::SUCCESS
}
