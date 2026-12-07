//! How a session ends and how it copes with more requests than it runs at once.

use super::fake_uqd::FakeUqd;
use super::*;

/// The next line with an id (a reply), skipping events.
async fn next_reply(r: &mut (impl AsyncBufReadExt + Unpin)) -> Value {
    loop {
        let v = next(r).await;
        if v.get("id").is_some() {
            return v;
        }
    }
}

#[tokio::test]
async fn a_full_request_queue_answers_busy() {
    let uqd = FakeUqd::start().await;
    let (mut in_w, in_r) = duplex(1 << 16);
    let (out_w, out_r) = duplex(1 << 16);
    let addr = uqd.addr().to_owned();
    let task = tokio::spawn(async move {
        run_with_bus(in_r, out_w, Some(&addr), Some(NO_BUS), no_locks(), None).await
    });
    let mut out = BufReader::new(out_r);
    assert_eq!(next(&mut out).await["data"]["uqd_up"], true);

    // GetTheme never answers, so the first MAX_IN_FLIGHT calls hold every slot.
    let busy_id = MAX_IN_FLIGHT + 1;
    let lines: String = (1..=busy_id)
        .map(|id| format!("{{\"v\":1,\"id\":{id},\"call\":\"GetTheme\"}}\n"))
        .collect();
    in_w.write_all(lines.as_bytes()).await.unwrap();
    let reply = tokio::time::timeout(Duration::from_secs(5), next_reply(&mut out))
        .await
        .expect("the request over the limit is answered at once, not queued");
    assert_eq!(reply, json!({"v":1,"id":busy_id,"err":"busy"}));

    drop(in_w);
    let code = tokio::time::timeout(Duration::from_secs(3), task)
        .await
        .expect("run returns on stdin EOF with calls still waiting on uqd")
        .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
}

#[tokio::test]
async fn a_closed_stdout_ends_the_session() {
    let (in_w, in_r) = duplex(4096);
    let (out_w, out_r) = duplex(4096);
    drop(out_r);
    let task = tokio::spawn(run_with_bus(
        in_r,
        out_w,
        Some(NO_BUS),
        Some(NO_BUS),
        no_locks(),
        None,
    ));
    // stdin stays open: only the failed write of Hello can end the session.
    let code = tokio::time::timeout(Duration::from_secs(3), task)
        .await
        .expect("run returns without waiting for stdin EOF")
        .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
    drop(in_w);
}

#[tokio::test]
async fn a_write_error_cancels_stop() {
    let (w, r) = duplex(64);
    drop(r);
    let (tx, rx) = mpsc::channel(4);
    let stop = CancellationToken::new();
    let writer = tokio::spawn(write_loop(w, rx, stop.clone()));
    tx.send(Outbound::Ok {
        id: 1,
        ok: json!("pong"),
    })
    .await
    .unwrap();
    tokio::time::timeout(Duration::from_secs(2), stop.cancelled())
        .await
        .expect("stop is cancelled");
    tokio::time::timeout(Duration::from_secs(2), writer)
        .await
        .expect("the writer ends")
        .unwrap();
}
