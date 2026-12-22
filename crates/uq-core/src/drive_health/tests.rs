use super::udisks::{Ask, read};
use super::*;
use crate::test_bus::{connect, private_bus};

fn hdd(s: Smart) -> Report {
    drive(Kind::Hdd, Ok(s))
}

fn drive(kind: Kind, smart: Result<Smart, NoSmart>) -> Report {
    grade(Drive {
        id: "d1".into(),
        name: "Disk".into(),
        kind,
        size: 1,
        holds: Vec::new(),
        smart,
    })
}

fn keys(r: &Report) -> Vec<&str> {
    r.findings.iter().map(|f| f.key).collect()
}

fn bad(n: u64) -> Smart {
    Smart {
        bad_sectors: Some(n),
        ..Smart::default()
    }
}

#[test]
fn a_healthy_drive_has_nothing_to_say() {
    let r = hdd(Smart {
        bad_sectors: Some(0),
        media_errors: Some(0),
        percent_used: Some(99),
        selftest: "success".into(),
        ..Smart::default()
    });
    assert_eq!(r.level, Level::Good);
    assert_eq!((r.findings.len(), r.advice.as_str()), (0, ""));
}

#[test]
fn a_drive_that_passed_with_many_bad_sectors_is_failing() {
    // KDE bug 429331: the drive's own verdict was "passed" with 1640 pending sectors.
    let r = hdd(bad(1640));
    assert_eq!(r.level, Level::Failing);
    assert!(r.findings[0].text.contains("1640 bad sectors"));
    assert!(r.advice.starts_with("Copy everything"));
    assert_eq!(hdd(bad(1)).level, Level::Watch);
    assert!(hdd(bad(1)).findings[0].text.contains("1 bad sector,"));
    assert_eq!(drive(Kind::Ssd, Ok(bad(1640))).level, Level::Watch);
}

#[test]
fn every_warning_is_judged_and_the_worst_comes_first() {
    let r = drive(
        Kind::Ssd,
        Ok(Smart {
            critical: ["temperature", "spare", "pmr_readonly"]
                .map(String::from)
                .to_vec(),
            media_errors: Some(2),
            percent_used: Some(104),
            attrs_failing: 1,
            selftest: "known_seg_fail".into(),
            ..Smart::default()
        }),
    );
    assert_eq!(r.level, Level::Failing);
    assert_eq!(
        keys(&r),
        [
            "spare",
            "hot",
            "warning",
            "data-errors",
            "self-test",
            "limits",
            "worn"
        ]
    );
    for w in ["degraded", "readonly"] {
        let s = Smart {
            critical: vec![w.into()],
            ..Smart::default()
        };
        assert_eq!(drive(Kind::Ssd, Ok(s)).level, Level::Failing, "{w}");
    }
    for ok in ["success", "aborted", "interrupted", "inprogress", ""] {
        assert!(!selftest_failed(ok), "{ok}");
    }
    assert!(selftest_failed("error_read") && selftest_failed("fatal"));
}

#[test]
fn a_hot_drive_gets_advice_on_heat() {
    let r = drive(
        Kind::Ssd,
        Ok(Smart {
            critical: vec!["temperature".into()],
            ..Smart::default()
        }),
    );
    assert_eq!(r.level, Level::Watch);
    assert!(r.advice.contains("fans"));
}

#[test]
fn an_unknown_drive_says_why() {
    for why in [NoSmart::Unsupported, NoSmart::Off, NoSmart::NotYet] {
        let r = drive(Kind::Other, Err(why));
        assert_eq!((r.level, r.advice.as_str()), (Level::Unknown, why.text()));
        assert_eq!(r.updated, None);
    }
}

#[test]
fn a_finding_is_new_once_and_again_when_it_grows_or_returns() {
    let mut rec = Record::default();
    assert_eq!(rec.take_new(&hdd(bad(3))).len(), 1);
    assert_eq!(rec.take_new(&hdd(bad(3))), []);
    assert_eq!(rec.take_new(&hdd(bad(8)))[0].count, 8);
    // Unplugged from its health reading: what was said stays said.
    assert_eq!(
        rec.take_new(&drive(Kind::Hdd, Err(NoSmart::NotYet))).len(),
        0
    );
    assert_eq!(rec.take_new(&hdd(bad(8))), []);
    assert_eq!(rec.take_new(&hdd(bad(0))), []);
    assert_eq!(rec, Record::default());
    assert_eq!(rec.take_new(&hdd(bad(1))).len(), 1);
}

#[test]
fn the_record_survives_a_restart_and_a_broken_file() {
    let d = tempfile::tempdir().unwrap();
    let mut rec = Record::default();
    rec.take_new(&hdd(bad(3)));
    rec.save(d.path()).unwrap();
    assert_eq!(Record::load(d.path()), rec);
    std::fs::write(Record::path(d.path()), "{").unwrap();
    assert_eq!(Record::load(d.path()), Record::default());
}

#[tokio::test]
async fn drives_are_read_from_udisks() {
    let bus = private_bus();
    let service = connect(&bus).await;
    let state = fake::serve(&service).await;
    state.lock().unwrap().bad = 24;
    let conn = connect(&bus).await;
    let got = read(&conn, Ask::IfOld).await.unwrap();
    assert!(state.lock().unwrap().updates.is_empty(), "nothing is old");
    let names: Vec<&str> = got.iter().map(|d| d.name.as_str()).collect();
    // The one with `/` first, through its encrypted volume; no DVD drive.
    assert_eq!(
        names,
        ["SAMSUNG MZVLB256", "ST1000LM048-2E7172", "SanDisk Cruzer"]
    );
    assert_eq!(got[0].holds, ["/", "/home"]);
    let ssd = got[0].smart.as_ref().unwrap();
    assert_eq!(
        (ssd.percent_used, ssd.temp_c, ssd.hours, ssd.media_errors),
        (Some(7), Some(41), Some(8760), Some(0))
    );
    let disk = got[1].smart.as_ref().unwrap();
    assert_eq!(
        (disk.bad_sectors, disk.temp_c, disk.hours),
        (Some(24), Some(34), Some(12345))
    );
    assert_eq!(
        [got[0].kind, got[1].kind, got[2].kind],
        [Kind::Ssd, Kind::Hdd, Kind::Other]
    );
    assert_eq!(got[2].smart, Err(NoSmart::Unsupported));
}

#[tokio::test]
async fn an_old_reading_is_asked_for_again_without_waking_a_disk_or_a_prompt() {
    let bus = private_bus();
    let service = connect(&bus).await;
    let state = fake::serve(&service).await;
    let conn = connect(&bus).await;
    let old = |asleep| {
        let mut s = state.lock().unwrap();
        (s.updated, s.asleep) = (1000, asleep);
        s.updates.clear();
    };
    old(false);
    read(&conn, Ask::No).await.unwrap();
    assert!(state.lock().unwrap().updates.is_empty());
    read(&conn, Ask::IfOld).await.unwrap();
    let mut asked = state.lock().unwrap().updates.clone();
    asked.sort();
    let quiet = "auth.no_user_interaction";
    // The first to answer makes both readings new in the fake; both were old when it looked.
    assert_eq!(asked, [vec![quiet], vec![quiet, "nowakeup"]]);
    old(true);
    let got = read(&conn, Ask::Now).await.unwrap();
    assert_eq!(state.lock().unwrap().updates, [[quiet], [quiet]]);
    assert!(got[1].smart.is_ok());
    // Never read: not known, rather than healthy.
    state.lock().unwrap().updated = 0;
    let got = read(&conn, Ask::No).await.unwrap();
    assert_eq!(got[0].smart, Err(NoSmart::NotYet));
    assert_eq!(got[1].smart, Err(NoSmart::NotYet));
}

#[tokio::test]
async fn no_udisks_is_an_error() {
    let bus = private_bus();
    let conn = connect(&bus).await;
    assert!(read(&conn, Ask::Now).await.is_err());
}
