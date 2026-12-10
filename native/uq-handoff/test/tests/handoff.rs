//! uq_handoff.rs, as an app would use it.
use std::path::Path;
use uq_handoff::*;

const RESULT_CLEAN: &str = r#"{"event":"progress","percent":50}
{"event":"result","clean":true,"findings":[],"pack_errors":[]}"#;

#[test]
fn clean_needs_exit_0_and_clean_true() {
    assert_eq!(read_scan(Some(0), RESULT_CLEAN, ""), ScanAnswer::Clean);
    assert!(matches!(read_scan(Some(2), RESULT_CLEAN, ""), ScanAnswer::Failed(_)));
}

#[test]
fn threats_are_named_once() {
    let out = r#"{"event":"result","clean":false,"findings":[{"path":"/a","threat_name":"Eicar"},{"path":"/b","threat_name":"Eicar"},{"path":"/c"}]}"#;
    let a = read_scan(Some(1), out, "");
    assert_eq!(a.threat_names(), "Eicar, unknown threat");
    let ScanAnswer::Threats(f) = a else { panic!("threats expected") };
    assert_eq!(f[0], Finding { path: "/a".into(), threat: "Eicar".into() });
}

#[test]
fn busy_errors_and_silence() {
    assert_eq!(read_scan(Some(3), "", ""), ScanAnswer::Busy);
    let pack = r#"{"event":"result","clean":false,"findings":[],"pack_errors":[{"error":"freshclam failed"}]}"#;
    assert_eq!(read_scan(Some(4), pack, ""), ScanAnswer::Failed("freshclam failed".into()));
    assert_eq!(read_scan(Some(2), "", "\n  boom \n"), ScanAnswer::Failed("boom".into()));
    assert_eq!(read_scan(None, "", ""), ScanAnswer::Failed("oysterAV gave no result".into()));
    assert_eq!(ScanAnswer::Clean.threat_names(), "");
    assert!(matches!(read_scan(Some(5), "", ""), ScanAnswer::Failed(w) if w.contains("ClamAV")));
    assert_eq!(read_scan(Some(5), "", "no pack\n"), ScanAnswer::Failed("no pack".into()));
    // The first stderr line wins over a pack error.
    assert_eq!(read_scan(Some(2), pack, "no database\n"), ScanAnswer::Failed("no database".into()));
    // A clean result with a pack error is not clean.
    let half = r#"{"event":"result","clean":true,"findings":[],"pack_errors":[{"error":"yara skipped"}]}"#;
    assert_eq!(read_scan(Some(0), half, ""), ScanAnswer::Failed("yara skipped".into()));
}

#[test]
fn exit_1_is_a_threat_even_unnamed() {
    let a = read_scan(Some(1), r#"{"event":"result","clean":false,"findings":[]}"#, "");
    assert_eq!(a.threat_names(), "unknown threat");
}

#[test]
fn percent() {
    assert_eq!(scan_percent(r#"{"event":"progress","percent":140}"#), Some(100.0));
    assert_eq!(scan_percent(r#"{"event":"result"}"#), None);
    assert_eq!(scan_percent("nope"), None);
}

#[test]
fn oyst_cli_and_missing_text() {
    assert_eq!(oyst_cli("UQ_HANDOFF_TEST_UNSET"), Path::new(OYST_CLI));
    assert!(OYST_MISSING.contains(OYST_PACKAGE));
}

#[test]
fn fetch_arguments() {
    let a = fetch_args("https://x/y.zip", Path::new("/tmp/y.zip"), "romforge", Some("ab"));
    let a: Vec<_> = a.iter().map(|s| s.to_str().unwrap()).collect();
    assert_eq!(
        a,
        ["fetch", "https://x/y.zip", "--to", "/tmp/y.zip", "--from", "romforge", "--json", "--checksum", "sha256:ab"]
    );
    assert_eq!(fetch_args("u", Path::new("/f"), "s", None).len(), 7);
}

#[test]
fn fetch_lines_and_outcomes() {
    let p = read_fetch_line(r#"{"event":"progress","received":5,"size":10}"#);
    assert_eq!(p, FetchEvent::Progress { received: 5, size: Some(10) });
    assert_eq!(read_fetch_line(r#"{"event":"failed","error":"404"}"#), FetchEvent::Failed("404".into()));
    assert_eq!(read_fetch_line("junk"), FetchEvent::Other);
    assert_eq!(fetch_outcome(Some(0), None), FetchOutcome::Done);
    assert_eq!(fetch_outcome(Some(1), Some("404".into())), FetchOutcome::Failed(Some("404".into())));
    assert_eq!(fetch_outcome(Some(1), Some(String::new())), FetchOutcome::Failed(None));
    assert_eq!(fetch_outcome(Some(2), None), FetchOutcome::NotTaken);
    assert_eq!(fetch_outcome(Some(3), None), FetchOutcome::Cancelled);
    assert_eq!(fetch_outcome(None, None), FetchOutcome::NotTaken);
}

#[test]
fn hauler_program_default() {
    assert_eq!(hauler_program("UQ_HANDOFF_TEST_UNSET").as_deref(), Some(HAULER));
}
