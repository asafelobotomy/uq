use super::*;
use crate::notify::RecordingNotifier;
use uq_core::drive_health::fake;
use uq_core::test_bus::{connect, private_bus};

#[tokio::test]
async fn a_problem_is_announced_once_and_again_when_it_grows() {
    let bus = private_bus();
    let service = connect(&bus).await;
    let disks = fake::serve(&service).await;
    let t = tempfile::tempdir().unwrap();
    let n = RecordingNotifier::default();
    let look = || pass(Some(&bus.address), t.path(), &n);

    look().await;
    assert!(
        n.sent.lock().unwrap().is_empty(),
        "healthy drives are quiet"
    );

    disks.lock().unwrap().bad = 8;
    look().await;
    look().await;
    let sent = n.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].0, "Your hard disk ST1000LM048-2E7172 needs a look");
    assert_eq!(
        sent[0].1,
        "It has 8 bad sectors, spots that can no longer hold data. It holds /mnt/storage. It may keep working for years, but make sure its files are backed up. See Settings › Problems."
    );
    assert!(n.urgent.lock().unwrap().is_empty());

    disks.lock().unwrap().bad = 1640;
    look().await;
    look().await;
    let urgent = n.urgent.lock().unwrap().clone();
    assert_eq!(urgent.len(), 1);
    assert_eq!(urgent[0].0, "Your hard disk ST1000LM048-2E7172 is failing");
    assert!(urgent[0].1.contains("Copy everything you want to keep"));
}

#[tokio::test]
async fn the_drive_with_the_system_names_what_it_holds() {
    let bus = private_bus();
    let service = connect(&bus).await;
    let disks = fake::serve(&service).await;
    disks.lock().unwrap().critical = vec!["spare".into()];
    let t = tempfile::tempdir().unwrap();
    let n = RecordingNotifier::default();
    pass(Some(&bus.address), t.path(), &n).await;
    let urgent = n.urgent.lock().unwrap().clone();
    assert_eq!(urgent[0].0, "Your SSD SAMSUNG MZVLB256 is failing");
    assert!(urgent[0].1.contains("It holds / and /home."));
}

#[tokio::test]
async fn without_udisks_nothing_is_said() {
    let bus = private_bus();
    let t = tempfile::tempdir().unwrap();
    let n = RecordingNotifier::default();
    pass(Some(&bus.address), t.path(), &n).await;
    pass(Some("unix:path=/nonexistent"), t.path(), &n).await;
    assert!(n.sent.lock().unwrap().is_empty());
    assert!(!Record::path(t.path()).exists());
}

#[tokio::test]
async fn a_warning_that_did_not_get_through_is_given_again() {
    use std::sync::atomic::Ordering::SeqCst;
    let bus = private_bus();
    let service = connect(&bus).await;
    let disks = fake::serve(&service).await;
    let t = tempfile::tempdir().unwrap();
    let n = RecordingNotifier::default();
    let look = || pass(Some(&bus.address), t.path(), &n);
    disks.lock().unwrap().bad = 8;
    n.down.store(true, SeqCst);
    look().await;
    assert_eq!(Record::load(t.path()), Record::default());
    n.down.store(false, SeqCst);
    look().await;
    look().await;
    assert_eq!(n.sent.lock().unwrap().len(), 1);
    // The same for one that got worse.
    disks.lock().unwrap().bad = 1640;
    n.down.store(true, SeqCst);
    look().await;
    n.down.store(false, SeqCst);
    look().await;
    look().await;
    assert_eq!(n.urgent.lock().unwrap().len(), 1);
}
