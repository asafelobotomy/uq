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

#[test]
fn a_closed_app_is_said_once_in_a_while() {
    let reg = Registry::builtin();
    let mut w = Watch::default();
    let t = Instant::now();
    let said = w.line(&killed(1, "browser"), reg, t).unwrap();
    assert_eq!(said.0, "Memory ran out, so browser was closed");
    // Its next process soon after, then much later; another app at once.
    assert_eq!(w.line(&killed(2, "browser"), reg, t + QUIET / 2), None);
    assert!(w.line(&killed(3, "game"), reg, t + QUIET / 2).is_some());
    assert!(w.line(&killed(4, "browser"), reg, t + QUIET * 2).is_some());
    let gave_up = line("notifd.service: Failed with result 'start-limit-hit'.");
    assert_eq!(
        w.line(&gave_up, reg, t).unwrap().0,
        "notifd stopped working"
    );
    // Other problems are on the page only.
    assert_eq!(
        w.line(&line("NVRM: Xid (PCI:0000:01:00): 79"), reg, t),
        None
    );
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
    let any = follow(&program, &mut w, Registry::builtin(), &n, &hypr)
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
    say(&("notifd stopped working".into(), "Why.".into()), &n, &hypr).await;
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
