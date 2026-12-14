//! `uqpad`: the controller daemon. `uqpad feed FIFO` plays a test script into a stand-in pad.

/// uQ's shared log format and crash records (native/uq-diag), vendored by path.
#[path = "../../../native/uq-diag/uq_diag.rs"]
#[allow(dead_code)]
mod uq_diag;

use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use uqpad::clients::Clients;
use uqpad::config::{Config, OskAuto, config_path, socket_path};
use uqpad::hypr::{Compositor, Hypr, NoCompositor};
use uqpad::ipc::Request;
use uqpad::pad::watch::Pads;
use uqpad::server::Core;
use uqpad::wl::Wayland;
use uqpad::{focus, hypr};

/// How often the sticks are turned into movement.
const TICK: Duration = Duration::from_millis(8);
/// How often the focused window is looked at again (a game opens its controller after it starts).
const RECHECK: Duration = Duration::from_secs(2);

/// Window commands go to Hyprland when there is one.
enum Session {
    Hypr(Hypr),
    Other(NoCompositor),
}

impl Compositor for Session {
    fn eval(&mut self, lua: &str) {
        match self {
            Session::Hypr(h) => h.eval(lua),
            Session::Other(n) => n.eval(lua),
        }
    }
}

fn poll(fds: &[RawFd], timeout: Option<Duration>) -> Vec<RawFd> {
    let mut set: Vec<libc::pollfd> = fds
        .iter()
        .map(|fd| libc::pollfd {
            fd: *fd,
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();
    let ms = timeout.map_or(-1, |t| t.as_millis().max(1) as i32);
    // SAFETY: `set` is a valid array of `set.len()` pollfds for the duration of the call.
    let n = unsafe { libc::poll(set.as_mut_ptr(), set.len() as libc::nfds_t, ms) };
    if n <= 0 {
        return Vec::new();
    }
    set.iter()
        .filter(|p| p.revents != 0)
        .map(|p| p.fd)
        .collect()
}

fn listen(sock: &Path) -> Result<UnixListener, String> {
    if let Some(parent) = sock.parent() {
        let _ = std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent);
    }
    // A leftover socket from a crash would refuse to bind; a live daemon would answer.
    if UnixStream::connect(sock).is_ok() {
        return Err("already running".into());
    }
    let _ = std::fs::remove_file(sock);
    let listener = UnixListener::bind(sock).map_err(|e| format!("{}: {e}", sock.display()))?;
    let _ = std::fs::set_permissions(sock, std::fs::Permissions::from_mode(0o600));
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(listener)
}

fn check_focus(core: &mut Core<Wayland, Session>) {
    let Session::Hypr(h) = &core.compositor else {
        return;
    };
    let window = h.active_window();
    let holds = window
        .as_ref()
        .is_some_and(|w| focus::holds_pad(Path::new("/proc"), w.pid, std::process::id() as i32));
    core.focus(window, holds);
}

/// The Wayland connection stopped. A hang-up is the end of the session (logout, shutdown): stop
/// quietly with exit 0, so systemd neither restarts uqpad nor marks it failed and Settings ›
/// Problems doesn't list it. Anything else is PAD-001.
fn session_over(e: uqpad::wl::LostConnection) -> Result<(), String> {
    if e.gone {
        tracing::info!("stopping: the compositor has gone ({})", e.message);
        Ok(())
    } else {
        Err(format!("the compositor connection failed: {}", e.message))
    }
}

fn daemon() -> Result<(), String> {
    let wayland = Wayland::connect()?;
    let session = Hypr::from_env().map_or(Session::Other(NoCompositor), Session::Hypr);
    let events = match &session {
        Session::Hypr(h) => h
            .events()
            .map_err(|e| tracing::warn!("[PAD-003] no Hyprland event socket: {e}"))
            .ok(),
        Session::Other(_) => None,
    };
    let listener = listen(&socket_path())?;
    let fake = std::env::var_os("UQPAD_FAKE_DEVICE").map(PathBuf::from);
    let mut pads = Pads::new(Path::new("/dev/input"), fake);
    let config = Config::load(&config_path());
    // Watching text fields for the automatic on-screen keyboard, unless it is off or another
    // input method (fcitx5, IBus ...) is running: only one can hold the seat.
    let mut fields = (config.osk_auto != OskAuto::Off && !uqpad::im::other_running())
        .then(uqpad::im::Watch::connect)
        .flatten();
    let mut core = Core::new(wayland, session, config);
    core.set_pads(pads.names(), pads.any_confirms_east());
    check_focus(&mut core);
    let mut clients = Clients::default();
    let start = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_check = Instant::now();
    let mut pad_events = Vec::new();
    let mut watching = 0;
    loop {
        if let Err(e) = core.sink.flush() {
            return session_over(e);
        }
        let outbox = std::mem::take(&mut core.outbox);
        clients.broadcast(&outbox);

        let ticking = core.mapper.wants_tick();
        let timeout = if ticking {
            Some(TICK.saturating_sub(last_tick.elapsed()))
        } else if events.is_some() && !pads.devices.is_empty() {
            Some(RECHECK)
        } else {
            None
        };
        let mut fds = vec![core.sink.fd(), listener.as_raw_fd()];
        fds.extend(pads.notify_fd());
        fds.extend(events.as_ref().map(|e| e.as_raw_fd()));
        fds.extend(pads.devices.iter().map(|d| d.fd()));
        fds.extend(clients.fds());
        fds.extend(fields.as_ref().map(|w| w.fd()));
        let ready = poll(&fds, timeout);

        if ready.contains(&core.sink.fd())
            && let Err(e) = core.sink.read()
        {
            return session_over(e);
        }
        if pads.notify_fd().is_some_and(|fd| ready.contains(&fd)) {
            pads.drain_notify();
            if pads.rescan() {
                core.set_pads(pads.names(), pads.any_confirms_east());
            }
        }
        pad_events.clear();
        if pads.read(&ready, &mut pad_events) {
            core.set_pads(pads.names(), pads.any_confirms_east());
        }
        let now = start.elapsed().as_millis() as u64;
        for ev in pad_events.drain(..) {
            core.pad(ev, now);
        }
        if let Some(w) = fields.as_mut().filter(|w| ready.contains(&w.fd())) {
            match w.read() {
                Some(changes) => changes.into_iter().for_each(|f| core.text_field(f, now)),
                None => tracing::info!("stopped watching text fields: the connection closed"),
            }
            if !w.alive() {
                fields = None;
            }
        }
        if ticking && last_tick.elapsed() >= TICK {
            core.tick(now, last_tick.elapsed().as_millis() as u64);
            last_tick = Instant::now();
        } else if !ticking {
            last_tick = Instant::now();
        }

        let mut focus_moved = false;
        if let Some(mut ev) = events.as_ref().filter(|e| ready.contains(&e.as_raw_fd())) {
            use std::io::Read;
            let mut buf = [0u8; 8192];
            loop {
                match ev.read(&mut buf) {
                    Ok(0) => {
                        // Hyprland is exiting: the session is over, not a fault.
                        tracing::info!("stopping: Hyprland closed its event socket");
                        return Ok(());
                    }
                    Ok(n) => focus_moved |= hypr::focus_event(&String::from_utf8_lossy(&buf[..n])),
                    Err(_) => break,
                }
            }
        }
        if focus_moved || (events.is_some() && last_check.elapsed() >= RECHECK) {
            check_focus(&mut core);
            last_check = Instant::now();
        }

        if ready.contains(&listener.as_raw_fd()) {
            clients.accept(&listener);
        }
        let mut reload = false;
        clients.read(&ready, |req| {
            reload |= req == Request::Reload;
            core.request(req)
        });
        if reload {
            core.set_config(Config::load(&config_path()));
        }
        // The shell went away with its keyboard or a panel up: the buttons are the desktop's again.
        let now_watching = clients.watchers();
        if now_watching == 0 && watching > 0 {
            core.shell_gone();
        }
        watching = now_watching;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [cmd, fifo] = args.as_slice()
        && cmd == "feed"
    {
        if let Err(e) = uqpad::feed::run(Path::new(fifo)) {
            eprintln!("uqpad feed: {e}");
            std::process::exit(1);
        }
        return;
    }
    if !args.is_empty() {
        eprintln!(
            "usage: uqpad            run the controller daemon\n       uqpad feed FIFO  play a test script (stdin) into a stand-in controller"
        );
        std::process::exit(2);
    }
    // wayland-backend logs every connection error it returns to us, and we log those ourselves.
    let mut filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    if !std::env::var("RUST_LOG").is_ok_and(|v| v.contains("wayland_backend")) {
        filter = filter.add_directive("wayland_backend=off".parse().unwrap());
    }
    uq_diag::init_with("uqpad", filter);
    if let Err(e) = daemon() {
        tracing::error!("[PAD-001] uqpad stopped: {e}");
        std::process::exit(1);
    }
}
