//! The set of connected gamepads: found at start, then kept current as they come and go.

use super::PadEvent;
use super::evdev::Device;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};

pub struct Pads {
    dir: PathBuf,
    pub devices: Vec<Device>,
    /// inotify on the input directory: a node appears, then udev gives the user access to it.
    notify: Option<OwnedFd>,
    /// The stand-in pad of the live checks is kept whatever the directory says.
    fake: Option<PathBuf>,
}

impl Pads {
    /// `dir` is /dev/input. `fake` adds a FIFO as a pad (`UQPAD_FAKE_DEVICE`, for the live checks).
    pub fn new(dir: &Path, fake: Option<PathBuf>) -> Pads {
        // SAFETY: inotify_init1 returns a new descriptor we own, or -1.
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        let notify = (fd >= 0).then(|| {
            // SAFETY: fd was just returned to us and is owned by nothing else.
            let owned = unsafe { OwnedFd::from_raw_fd(fd) };
            if let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()) {
                // SAFETY: `c` is a valid NUL-terminated path for the call's duration.
                unsafe {
                    libc::inotify_add_watch(
                        fd,
                        c.as_ptr(),
                        libc::IN_CREATE | libc::IN_ATTRIB | libc::IN_DELETE,
                    )
                };
            }
            owned
        });
        let mut pads = Pads {
            dir: dir.to_path_buf(),
            devices: Vec::new(),
            notify,
            fake,
        };
        pads.rescan();
        pads
    }

    pub fn notify_fd(&self) -> Option<RawFd> {
        self.notify.as_ref().map(|f| f.as_raw_fd())
    }

    /// Empty the inotify queue (what changed doesn't matter: the directory is read again).
    pub fn drain_notify(&self) {
        let Some(fd) = self.notify_fd() else { return };
        let mut buf = [0u8; 4096];
        // SAFETY: reads at most buf.len() bytes into buf from a descriptor we own.
        while unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
    }

    /// Open pads that appeared. Returns whether the set changed.
    pub fn rescan(&mut self) -> bool {
        let before = self.devices.len();
        if let Some(fake) = self.fake.clone()
            && !self.devices.iter().any(|d| d.path == fake)
        {
            match Device::open_fake(&fake) {
                Ok(d) => self.devices.push(d),
                Err(e) => tracing::warn!(
                    "[PAD-002] couldn't open the test controller {}: {e}",
                    fake.display()
                ),
            }
        }
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return self.devices.len() != before;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_event = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("event"));
            if !is_event || self.devices.iter().any(|d| d.path == path) {
                continue;
            }
            // Not readable yet (udev hasn't tagged it) or not a pad: both are quiet. The
            // attribute change that grants access brings us back here.
            if let Ok(Some(d)) = Device::open(&path) {
                tracing::info!("controller connected: {} ({})", d.name, path.display());
                self.devices.push(d);
            }
        }
        self.devices.len() != before
    }

    /// Read every pad that has something. Pads that fail are dropped, releasing what they held.
    /// Returns whether one was dropped.
    pub fn read(&mut self, ready: &[RawFd], out: &mut Vec<PadEvent>) -> bool {
        let before = self.devices.len();
        self.devices.retain_mut(|d| {
            if !ready.contains(&d.fd()) {
                return true;
            }
            match d.read(out) {
                Ok(()) => true,
                Err(_) => {
                    tracing::info!("controller disconnected: {}", d.name);
                    d.release_all(out);
                    false
                }
            }
        });
        self.devices.len() != before
    }

    pub fn names(&self) -> Vec<String> {
        self.devices.iter().map(|d| d.name.clone()).collect()
    }

    pub fn any_confirms_east(&self) -> bool {
        self.devices.iter().any(|d| d.quirks().confirm_east)
    }
}
