//! Hyprland's two sockets: requests (`eval`, the focused window) and the event stream that says
//! when focus moves. Blocking, with short timeouts: a hung compositor must not hang the pad.

use crate::focus::Window;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_millis(800);

/// What the daemon asks the compositor to do. The real one is [`Hypr`]; tests record instead.
pub trait Compositor {
    /// Run Lua in the compositor. Failures are logged, never fatal.
    fn eval(&mut self, lua: &str);
}

#[derive(Debug, Clone)]
pub struct Hypr {
    dir: PathBuf,
}

impl Hypr {
    /// `None` outside a Hyprland session.
    pub fn from_env() -> Option<Hypr> {
        let get = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
        let dir = PathBuf::from(get("XDG_RUNTIME_DIR")?)
            .join("hypr")
            .join(get("HYPRLAND_INSTANCE_SIGNATURE")?);
        Some(Hypr { dir })
    }

    fn request(&self, req: &str) -> std::io::Result<String> {
        let mut s = UnixStream::connect(self.dir.join(".socket.sock"))?;
        s.set_read_timeout(Some(TIMEOUT))?;
        s.set_write_timeout(Some(TIMEOUT))?;
        s.write_all(req.as_bytes())?;
        let mut reply = String::new();
        s.take(1 << 20).read_to_string(&mut reply)?;
        Ok(reply)
    }

    /// The event socket, non-blocking, for the main loop's poll.
    pub fn events(&self) -> std::io::Result<UnixStream> {
        let s = UnixStream::connect(self.dir.join(".socket2.sock"))?;
        s.set_nonblocking(true)?;
        Ok(s)
    }

    /// The window that has the keyboard, or `None` on an empty workspace (or on any error).
    pub fn active_window(&self) -> Option<Window> {
        let reply = self.request("j/activewindow").ok()?;
        let v: serde_json::Value = serde_json::from_str(&reply).ok()?;
        let class = v["class"].as_str()?.to_string();
        Some(Window {
            class,
            title: v["title"].as_str().unwrap_or_default().to_string(),
            pid: v["pid"].as_i64().unwrap_or(0) as i32,
        })
    }
}

impl Compositor for Hypr {
    fn eval(&mut self, lua: &str) {
        match self.request(&format!("eval {lua}")) {
            Ok(r) if r.trim() == "ok" => {}
            Ok(r) => tracing::warn!(
                "[PAD-003] the compositor refused a controller command: {}",
                r.trim()
            ),
            Err(e) => tracing::warn!("[PAD-003] couldn't reach the compositor: {e}"),
        }
    }
}

/// Outside Hyprland (another compositor, the tests' sway): window commands do nothing.
pub struct NoCompositor;

impl Compositor for NoCompositor {
    fn eval(&mut self, _lua: &str) {}
}

/// Whether a chunk of the event stream says the focused window may have changed.
pub fn focus_event(chunk: &str) -> bool {
    chunk.lines().any(|l| {
        l.starts_with("activewindowv2>>")
            || l.starts_with("windowtitlev2>>")
            || l.starts_with("closewindow>>")
    })
}
