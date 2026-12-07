//! Forwarding uqd's signals: bad JSON is skipped, and a forwarder that ended can be restarted.

use super::*;
use crate::bridge::tests::fake_uqd::FakeUqd;

const NO_BUS: &str = "unix:path=/tmp/uq-no-such-bus";

async fn next_event(rx: &mut mpsc::Receiver<Outbound>) -> (String, Value) {
    let ev = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .expect("an event arrives")
        .expect("the channel is open");
    match ev {
        Outbound::Event { event, data } => (event, data),
        other => panic!("not an event: {other:?}"),
    }
}

#[test]
fn parse_json_refuses_bad_json() {
    assert_eq!(parse_json("{\"a\":1}"), Some(json!({"a": 1})));
    assert_eq!(parse_json("{bad"), None);
    assert_eq!(parse_json(""), None);
}

#[tokio::test]
async fn bad_signal_json_is_skipped_not_sent_as_null() {
    let uqd = FakeUqd::start().await;
    let link = Link::open(Some(uqd.addr())).await;
    let (tx, mut rx) = mpsc::channel(8);
    let stop = CancellationToken::new();
    let listener = link.restart_forwarder(&tx, &stop).await.unwrap();

    uqd.emit("SettingsChanged", &("not json",)).await;
    uqd.emit("SectionChanged", &("shell", "{bad")).await;
    uqd.emit("SectionChanged", &("shell", "{\"terminal\":null}"))
        .await;
    assert_eq!(
        next_event(&mut rx).await,
        (
            "SectionChanged".into(),
            json!({"domain": "shell", "value": {"terminal": null}})
        )
    );
    assert!(rx.try_recv().is_err(), "nothing else was forwarded");
    stop.cancel();
    let _ = listener.await;
}

#[tokio::test]
async fn an_ended_forwarder_is_restarted_on_the_same_connection() {
    let uqd = FakeUqd::start().await;
    let link = Link::open(Some(uqd.addr())).await;
    let (tx, mut rx) = mpsc::channel(8);
    let stop = CancellationToken::new();

    let first = link.restart_forwarder(&tx, &stop).await.unwrap();
    first.abort();
    assert!(first.await.is_err(), "the first forwarder ended");

    let second = link.restart_forwarder(&tx, &stop).await.unwrap();
    uqd.emit("ProfileChanged", &("work",)).await;
    assert_eq!(
        next_event(&mut rx).await,
        ("ProfileChanged".into(), json!({"id": "work"}))
    );
    stop.cancel();
    let _ = second.await;

    // No connection to subscribe on: the watch loop falls back to reconnecting.
    let down = Link::open(Some(NO_BUS)).await;
    assert!(down.restart_forwarder(&tx, &stop).await.is_none());
}
