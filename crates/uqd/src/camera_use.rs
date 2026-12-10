//! Which apps have a camera open, for the Status island's privacy indicator.
//!
//! Most apps (browsers, Zoom, Discord) open `/dev/video*` themselves rather than through
//! PipeWire, so the shell can't see them in the PipeWire graph. inotify reports every open and
//! close of a device node, so uqd waits for those and only then looks through `/proc/*/fd` for
//! who holds one. Nothing runs on a timer. The answer goes to
//! `$XDG_RUNTIME_DIR/uq-camera.json` (a JSON list of `{pid, app}`, `[]` when none), which
//! `services/PrivacyUse.qml` watches. PipeWire itself shows up when an app reads the camera
//! through it; the shell then names that app from its PipeWire stream.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use inotify::{EventMask, Inotify, WatchMask};

/// The file the shell reads.
pub const STATE_FILE: &str = "uq-camera.json";
/// Opens and closes come in bursts (a browser probes every camera at once).
const SETTLE: Duration = Duration::from_millis(250);

/// One process with a camera open.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CameraUser {
    pub pid: u32,
    pub app: String,
}

/// Whether `name` (a `/dev` entry) is a camera node.
fn is_camera(name: &str) -> bool {
    name.strip_prefix("video")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The cameras in `dev`.
fn cameras(dev: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dev)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_str().is_some_and(is_camera))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// The processes under `proc` (only the user's own are readable) holding a file under `dev`
/// that is a camera. Sorted, one entry per process.
pub fn scan(proc: &Path, dev: &Path) -> Vec<CameraUser> {
    let mut out = BTreeSet::new();
    let Ok(rd) = std::fs::read_dir(proc) else {
        return Vec::new();
    };
    for entry in rd.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) else {
            continue;
        };
        let holds = fds.flatten().any(|fd| {
            std::fs::read_link(fd.path()).is_ok_and(|t| {
                t.parent() == Some(dev)
                    && t.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(is_camera)
            })
        });
        if !holds {
            continue;
        }
        let app = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
        let app = app.trim();
        out.insert(CameraUser {
            pid,
            app: app.to_string(),
        });
    }
    out.into_iter().collect()
}

/// The state file's text for `users`.
pub fn render(users: &[CameraUser]) -> String {
    let list: Vec<serde_json::Value> = users
        .iter()
        .map(|u| serde_json::json!({ "pid": u.pid, "app": u.app }))
        .collect();
    serde_json::Value::Array(list).to_string()
}

fn arm(watches: &mut inotify::Watches, dev: &Path) {
    let _ = watches.add(dev, WatchMask::CREATE | WatchMask::DELETE);
    for cam in cameras(dev) {
        // A camera unplugged in between is caught by the /dev watch.
        let _ = watches.add(&cam, WatchMask::OPEN | WatchMask::CLOSE);
    }
}

fn write_state(path: &Path, text: &str, last: &mut String) {
    if text != last && uq_core::atomic::atomic_write(path, text).is_ok() {
        text.clone_into(last);
    }
}

/// Follow camera opens and closes until uqd stops, keeping `runtime/uq-camera.json` current.
/// Without inotify the file stays `[]`: the indicator then only shows PipeWire cameras.
pub async fn run(runtime: PathBuf) {
    let dev = PathBuf::from("/dev");
    let proc = PathBuf::from("/proc");
    let state = runtime.join(STATE_FILE);
    let mut last = String::new();
    write_state(&state, &render(&scan(&proc, &dev)), &mut last);
    let Ok(inotify) = Inotify::init() else { return };
    let mut watches = inotify.watches();
    arm(&mut watches, &dev);
    let Ok(mut stream) = inotify.into_event_stream(vec![0u8; 4096]) else {
        return;
    };
    while let Some(Ok(ev)) = stream.next().await {
        let mut mask = ev.mask;
        let mut rearm = ev
            .name
            .as_deref()
            .and_then(|n| n.to_str())
            .is_some_and(is_camera);
        // Let the burst settle.
        while let Ok(Some(Ok(e))) = tokio::time::timeout(SETTLE, stream.next()).await {
            mask |= e.mask;
            rearm |= e
                .name
                .as_deref()
                .and_then(|n| n.to_str())
                .is_some_and(is_camera);
        }
        if rearm || mask.intersects(EventMask::IGNORED | EventMask::Q_OVERFLOW) {
            arm(&mut stream.watches(), &dev);
        }
        write_state(&state, &render(&scan(&proc, &dev)), &mut last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn proc_entry(proc: &Path, pid: u32, comm: &str, targets: &[&Path]) {
        let fd = proc.join(pid.to_string()).join("fd");
        std::fs::create_dir_all(&fd).unwrap();
        std::fs::write(proc.join(pid.to_string()).join("comm"), format!("{comm}\n")).unwrap();
        for (i, t) in targets.iter().enumerate() {
            symlink(t, fd.join(i.to_string())).unwrap();
        }
    }

    #[test]
    fn camera_names() {
        assert!(is_camera("video0") && is_camera("video12"));
        assert!(
            !is_camera("video")
                && !is_camera("videox")
                && !is_camera("media0")
                && !is_camera("video0-old")
        );
    }

    #[test]
    fn finds_the_processes_holding_a_camera() {
        let t = tempfile::tempdir().unwrap();
        let (proc, dev) = (t.path().join("proc"), t.path().join("dev"));
        std::fs::create_dir_all(&dev).unwrap();
        for n in ["video0", "video1", "snd"] {
            std::fs::write(dev.join(n), "").unwrap();
        }
        proc_entry(
            &proc,
            40,
            "firefox",
            &[&dev.join("snd"), &dev.join("video0")],
        );
        proc_entry(&proc, 41, "firefox", &[&dev.join("video1")]);
        proc_entry(&proc, 7, "pipewire", &[&dev.join("video0")]);
        proc_entry(&proc, 9, "kyko", &[&dev.join("snd")]);
        proc_entry(&proc, 12, "zoom", &[Path::new("/elsewhere/video0")]);
        std::fs::create_dir_all(proc.join("self")).unwrap();
        let users = scan(&proc, &dev);
        let apps: Vec<(u32, &str)> = users.iter().map(|u| (u.pid, u.app.as_str())).collect();
        assert_eq!(apps, [(7, "pipewire"), (40, "firefox"), (41, "firefox")]);
        assert_eq!(render(&users[1..2]), r#"[{"app":"firefox","pid":40}]"#);
        assert_eq!(render(&[]), "[]");
    }

    #[test]
    fn lists_cameras_sorted() {
        let t = tempfile::tempdir().unwrap();
        for n in ["video2", "video0", "tty0"] {
            std::fs::write(t.path().join(n), "").unwrap();
        }
        let names: Vec<_> = cameras(t.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["video0", "video2"]);
    }
}
