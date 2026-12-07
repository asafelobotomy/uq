//! Counting a launch never holds the launch up for long.

use super::fake_uqd::FakeUqd;
use super::*;

#[tokio::test]
async fn record_launch_gives_up_after_record_wait() {
    // The fake uqd takes RecordLaunch and never answers.
    let uqd = FakeUqd::start().await;
    let link = uqd::Link::open(Some(uqd.addr())).await;
    assert!(link.is_up());
    let started = std::time::Instant::now();
    tokio::time::timeout(
        Duration::from_secs(10),
        launch::record_launch(&link, "app.desktop"),
    )
    .await
    .expect("record_launch returns well before the 20 s call timeout");
    let took = started.elapsed();
    assert!(took >= launch::RECORD_WAIT, "{took:?}");
    assert!(
        took < launch::RECORD_WAIT + Duration::from_secs(2),
        "{took:?}"
    );
}
