use super::*;
use crate::notify::RecordingNotifier;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;

fn killed(pid: u32, name: &str) -> String {
    let message =
        format!("Out of memory: Killed process {pid} ({name}) total-vm:9kB, anon-rss:2048kB");
    line(&message)
}

fn line(message: &str) -> String {
    json!({"__REALTIME_TIMESTAMP": "5", "_BOOT_ID": "b", "MESSAGE": message}).to_string()
}

fn said(t: Option<Todo>) -> Note {
    match t {
        Some(Todo::Say(n)) => n,
        t => panic!("{t:?}"),
    }
}

#[test]
fn a_closed_app_is_said_once_in_a_while() {
    let reg = Registry::builtin();
    let mut w = Watch::default();
    let t = Instant::now();
    let n = said(w.line(&killed(1, "browser"), reg, t));
    assert_eq!(n.summary, "Memory ran out, so browser was closed");
    assert_eq!(n.buttons[0].0, "See what uses memory");
    // Its next process soon after, then much later; another app at once.
    assert_eq!(w.line(&killed(2, "browser"), reg, t + QUIET / 2), None);
    assert!(w.line(&killed(3, "game"), reg, t + QUIET / 2).is_some());
    assert!(w.line(&killed(4, "browser"), reg, t + QUIET * 2).is_some());
}

#[test]
fn a_service_given_up_on_can_be_started_from_its_notification() {
    let reg = Registry::builtin();
    let t = Instant::now();
    let gave_up = |unit: &str, by: &str| {
        json!({"MESSAGE": format!("{unit}: Failed with result 'start-limit-hit'."), "_SYSTEMD_UNIT": by})
            .to_string()
    };
    let mut w = Watch::default();
    let n = said(w.line(&gave_up("notifd.service", "user@1000.service"), reg, t));
    assert_eq!(n.summary, "notifd stopped working");
    let start = |unit: &str, system| Act::Start {
        unit: unit.into(),
        system,
    };
    assert_eq!(n.buttons[0].1, start("notifd.service", false));
    let n = said(w.line(&gave_up("usbguard.service", "init.scope"), reg, t));
    assert_eq!(n.buttons[0].1, start("usbguard.service", true));
}

#[test]
fn the_kernels_and_apps_problems_are_said_when_their_code_asks() {
    let reg = Registry::builtin();
    let t = Instant::now();
    let mut w = Watch::default();
    let xid = line("NVRM: Xid (PCI:0000:01:00): 79");
    assert_eq!(
        said(w.line(&xid, reg, t)).summary,
        "The graphics card stopped answering"
    );
    assert_eq!(w.line(&xid, reg, t + QUIET * 2), None);
    assert!(w.line(&xid, reg, t + QUIET_LONG * 2).is_some());
    let clip = line("uqlip: [CLIP-002] no data-control");
    assert_eq!(
        said(w.line(&clip, reg, t)).buttons[0].1,
        Act::Fix("CLIP-002".into())
    );
    // The page alone has the ones that don't ask.
    assert_eq!(w.line(&line("uqd: [CLIP-001] disk full"), reg, t), None);
    let dump = json!({"MESSAGE": "Process 5 (viewer) of user 1000 dumped core.",
        "COREDUMP_EXE": "/usr/bin/viewer", "COREDUMP_SIGNAL_NAME": "SIGSEGV"})
    .to_string();
    match w.line(&dump, reg, t) {
        Some(Todo::Crash(name, n)) => {
            assert_eq!(
                (name.as_str(), n.summary.as_str()),
                ("viewer", "viewer crashed")
            );
        }
        t => panic!("{t:?}"),
    }
}

#[test]
fn a_bar_that_cannot_run_is_said() {
    let reg = Registry::builtin();
    let t = Instant::now();
    let mut w = Watch::default();
    let l = line("uq-shell.service: Scheduled restart job, restart counter is at 3.");
    let mut at = |s: u64| w.line(&l, reg, t + Duration::from_secs(s));
    // Now and then is nothing: it came back.
    for s in [0, 50, 100, 150, 200, 250] {
        assert_eq!(at(s), None, "{s}");
    }
    let told: Vec<_> = (300..310).filter_map(&mut at).collect();
    assert_eq!(told.len(), 1);
    assert_eq!(
        said(told.into_iter().next()).summary,
        "The bar can't stay up"
    );
}

/// uqd's own fix comes first; the person hears of it when the problem is back.
#[test]
fn a_problem_uqd_can_fix_is_said_only_when_it_returns() {
    let reg = Registry::builtin();
    let t = Instant::now();
    let mut w = Watch::default();
    let l = line("uqd: [HYPR-006] submap");
    assert!(matches!(w.line(&l, reg, t), Some(Todo::Fix(c, _)) if c == "HYPR-006"));
    let n = said(w.line(&l, reg, t + QUIET));
    assert_eq!(n.buttons[0].0, "Bring them back");
    assert_eq!(w.line(&l, reg, t + QUIET * 2), None);
    let later = t + QUIET_LONG * 2;
    assert!(matches!(w.line(&l, reg, later), Some(Todo::Fix(..))));
    assert!(matches!(w.line(&l, reg, later + QUIET), Some(Todo::Say(_))));
}

/// A `journalctl` that says two lines and ends.
#[tokio::test]
async fn the_journal_is_followed_and_told_about() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("lines"),
        format!("{}\nnot json\n{}\n", killed(1, "a"), killed(2, "b")),
    )
    .unwrap();
    let program = dir.path().join("journalctl");
    std::fs::write(&program, "#!/bin/sh\ncat \"${0%/*}/lines\"\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let n = RecordingNotifier::default();
    let hypr = HyprSocket::new(None, None);
    let mut w = Watch::default();
    let out = Out {
        notifier: &n,
        hypr: &hypr,
        state_dir: dir.path(),
    };
    let any = follow(&program, &[], &mut w, Registry::builtin(), &out)
        .await
        .unwrap();
    assert!(any);
    assert_eq!(n.sent.lock().unwrap().len(), 2);
}

/// With the notification server gone, Hyprland is asked to show it.
#[tokio::test]
async fn hyprland_shows_what_the_server_cannot() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let dir = tempfile::tempdir().unwrap();
    let sock = dir.path().join("hypr/sig");
    std::fs::create_dir_all(&sock).unwrap();
    let server = tokio::net::UnixListener::bind(sock.join(".socket.sock")).unwrap();
    let got = tokio::spawn(async move {
        let (mut s, _) = server.accept().await.unwrap();
        let mut buf = vec![0; 4096];
        let n = s.read(&mut buf).await.unwrap();
        s.write_all(b"ok").await.unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    });
    let n = RecordingNotifier::default();
    n.down.store(true, Ordering::SeqCst);
    let hypr = HyprSocket::new(Some(dir.path().into()), Some("sig".into()));
    let out = Out {
        notifier: &n,
        hypr: &hypr,
        state_dir: dir.path(),
    };
    out.say(Note::new("notifd stopped working", "Why.")).await;
    assert_eq!(
        got.await.unwrap(),
        "notify 0 15000 0 notifd stopped working. Why."
    );
}

#[tokio::test]
async fn an_unclean_end_is_told_once() {
    let dir = tempfile::tempdir().unwrap();
    let b = |id: &str| Boot {
        index: 0,
        boot_id: id.into(),
        first_entry: 1,
        last_entry: 2,
    };
    let n = RecordingNotifier::default();
    last_start(None, dir.path(), &n).await;
    // Not remembered until it got through.
    n.down.store(true, Ordering::SeqCst);
    last_start(Some((b("one"), End::Asleep)), dir.path(), &n).await;
    n.down.store(false, Ordering::SeqCst);
    for id in ["one", "one", "two"] {
        last_start(Some((b(id), End::Asleep)), dir.path(), &n).await;
    }
    let sent = n.sent.lock().unwrap();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].0, "The computer didn't wake from sleep");
}
