use std::collections::HashSet;

use serde_json::json;

use super::boots::{Boot, End, end_of, suspects, when};
use super::*;

fn line(t: i64, message: &str) -> String {
    json!({"__REALTIME_TIMESTAMP": t.to_string(), "MESSAGE": message, "_BOOT_ID": "b1"}).to_string()
}

fn read_lines(messages: &[&str]) -> Vec<Entry> {
    let reg = Registry::builtin();
    let mut closed = HashSet::new();
    messages
        .iter()
        .enumerate()
        .filter_map(|(i, m)| parse_line(&line(i as i64 + 1, m), reg, &mut closed))
        .collect()
}

#[test]
fn every_kind_of_line_gets_its_code() {
    for (code, message) in [
        (
            "SYS-004",
            "NVRM: Xid (PCI:0000:01:00): 79, pid=1, GPU has fallen off the bus.",
        ),
        (
            "SYS-004",
            "amdgpu 0000:03:00.0: amdgpu: ring gfx_0.0.0 timeout, signaled seq=1",
        ),
        (
            "SYS-005",
            "I/O error, dev sda, sector 2048 op 0x0:(READ) flags 0x0",
        ),
        (
            "SYS-005",
            "BTRFS error (device nvme0n1p2): parent transid verify failed",
        ),
        (
            "SYS-006",
            "mce: [Hardware Error]: CPU 0: Machine Check: 0 Bank 5: bea0",
        ),
        (
            "SYS-007",
            "CPU3: Core temperature above threshold, cpu clock throttled",
        ),
        (
            "SYS-008",
            "watchdog: BUG: soft lockup - CPU#1 stuck for 26s! [x:1]",
        ),
        (
            "SYS-008",
            "INFO: task sync:42 blocked for more than 122 seconds.",
        ),
        ("SYS-009", "snd_hda_intel 0000:0b:00.4: dma error: 0x28"),
    ] {
        let got = read_lines(&[message]);
        assert_eq!(got.len(), 1, "{message}");
        assert_eq!(got[0].code.as_deref(), Some(code), "{message}");
        assert_eq!(got[0].source, COMPUTER);
        let known = Registry::builtin().get(code).unwrap();
        assert_eq!(got[0].severity, known.severity);
    }
    assert!(read_lines(&["usb 1-1: new high-speed USB device number 5"]).is_empty());
}

#[test]
fn a_program_closed_for_memory_is_named_and_counted_once() {
    let term = r#"sending SIGTERM to process 4242 uid 1000 "browser": badness 900, VmRSS 5120 MiB"#;
    let kill = r#"sending SIGKILL to process 4242 uid 1000 "browser": badness 900, VmRSS 5120 MiB"#;
    let got = read_lines(&[term, kill]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].code.as_deref(), Some("SYS-003"));
    assert_eq!(got[0].source, "browser");
    assert_eq!(
        got[0].message,
        "browser was closed because memory ran out (it was using 5120 MB)"
    );

    let k = killed("Out of memory: Killed process 77 (game) total-vm:9kB, anon-rss:2097152kB, x")
        .unwrap();
    assert_eq!((k.name.as_str(), k.mb), ("game", Some(2048)));
    let k = killed(
        "Killed /user.slice/user-1000.slice/app-uq-firefox-12ab.scope due to memory pressure",
    )
    .unwrap();
    assert_eq!((k.name.as_str(), k.mb), ("firefox", None));
    assert_eq!(killed("mem avail: 10 of 100 MiB"), None);
}

#[test]
fn a_service_given_up_on_is_named() {
    let got = read_lines(&[
        "notifd.service: Failed with result 'exit-code'.",
        "notifd.service: Failed with result 'start-limit-hit'.",
    ]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].code.as_deref(), Some("SYS-010"));
    assert_eq!(got[0].source, "notifd");
}

#[test]
fn journalctl_is_asked_for_the_same_patterns() {
    let reg = Registry::builtin();
    let a = args(&Query::default(), reg);
    let grep = &a[a.iter().position(|x| x == "--grep").unwrap() + 1];
    assert!(grep.contains("soft lockup") && grep.contains("Killed process"));
    // SYS-009 is only information, so it isn't asked for unless wanted.
    assert!(!grep.contains("dma error"));
    let q = Query {
        min: Severity::Info,
        ..Query::default()
    };
    assert!(args(&q, reg).iter().any(|x| x.contains("dma error")));
}

fn dump(t: i64, exe: &str, unit: &str) -> String {
    json!({
        "__REALTIME_TIMESTAMP": t.to_string(),
        "COREDUMP_EXE": exe,
        "COREDUMP_SIGNAL_NAME": "SIGSEGV",
        "COREDUMP_USER_UNIT": unit,
        "MESSAGE": "Process 1 dumped core.\n\nStack trace of thread 1:\n#0  0x00007f raise (libc.so.6 + 0x1)\n#1  0x00007f _ZN4Game4drawEv (game + 0x2)\n",
    })
    .to_string()
}

#[test]
fn app_crashes_say_where_and_leave_out_the_rest() {
    let min = 60_000_000;
    let text = [
        dump(min, "/usr/bin/game", "app-uq-game-1.scope"),
        // Run in a terminal, being developed, or a helper.
        dump(2 * min, "/usr/bin/python3.14", "app-uq-kyko-1.scope"),
        dump(
            2 * min,
            "/home/u/x/target/debug/thing",
            "app-uq-thing-1.scope",
        ),
        dump(
            2 * min,
            "/usr/lib/browser/chrome_crashpad_handler",
            "app-browser-1.scope",
        ),
        // The session ends at 10 min: what falls over around it is part of that…
        line(10 * min, "Stopped target Current graphical user session."),
        dump(10 * min + 1, "/usr/lib/portal", "portal.service"),
        // …and Hyprland crashing just before is why it ended.
        dump(10 * min - 1, "/usr/bin/Hyprland", "wayland-wm.service"),
    ]
    .join("\n");
    let got = apps::parse(&text, Registry::builtin());
    let brief: Vec<(&str, &str)> = got
        .iter()
        .map(|e| (e.code.as_deref().unwrap(), e.source.as_str()))
        .collect();
    assert_eq!(brief, [("CRASH-006", "game"), ("CRASH-007", "Hyprland")]);
    assert_eq!(
        got[0].message,
        "game stopped on SIGSEGV in _ZN4Game4drawEv (game)"
    );
}

#[test]
fn a_start_that_never_shut_down_says_how_it_ended() {
    let entry_line = line(1, "PM: suspend entry (deep)");
    let exit_line = line(2, "PM: suspend exit");
    // Newest first.
    assert_eq!(end_of(&entry_line), Some(End::Asleep));
    assert_eq!(
        end_of(&format!("{exit_line}\n{entry_line}")),
        Some(End::Sudden)
    );
    assert_eq!(end_of(&line(1, "usb 1-1: reset")), Some(End::Sudden));
    assert_eq!(end_of(""), None);

    let b = |id: &str, last| Boot {
        index: 0,
        boot_id: id.into(),
        first_entry: last - 5,
        last_entry: last,
    };
    let shut = HashSet::from(["clean".to_string()]);
    let all = vec![
        b("old", 10),
        b("clean", 100),
        b("froze", 200),
        b("now", 300),
    ];
    let got = suspects(all, &shut, "now", 50, i64::MAX);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].boot_id, "froze");
    let e = boots::entry(&got[0], End::Asleep, Registry::builtin());
    assert_eq!(
        (e.code.as_deref(), e.severity),
        (Some("SYS-002"), Severity::Error)
    );
}

#[test]
fn times_are_read_as_journalctl_reads_them() {
    assert_eq!(when("-24h", 100_000), Some(100_000 - 86_400));
    assert_eq!(when("-30min", 10_000), Some(8_200));
    assert_eq!(when("-7d", 700_000), Some(95_200));
    assert_eq!(when("-", 1), None);
    assert_eq!(when("-5fortnights", 1), None);
}
