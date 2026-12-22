//! The page's `ui.*` settings: scroll bars and Reduce motion.

use super::*;

#[tokio::test]
async fn scroll_bars_are_settings() {
    let (r, page) = rig().await;
    let set = |field: &str, value| Op::SetScrollbar {
        field: field.into(),
        value,
    };
    let out = run(&page, Op::Refresh).await;
    assert_eq!(out.state["scrollbar_width"], "thin");
    assert_eq!(out.state["scrollbar_autohide"], false);
    let out = run(&page, set("width", json!("wide"))).await;
    assert_eq!(out.error, None);
    let out2 = run(&page, set("autohide", json!(true))).await;
    assert_eq!(out.state["scrollbar_width"], "wide");
    assert_eq!(out2.state["scrollbar_autohide"], true);
    assert!(r.state.lock().unwrap().settings.ui.scrollbar_autohide);
    assert!(
        run(&page, set("width", json!("huge")))
            .await
            .error
            .is_some()
    );
    assert!(
        run(&page, set("colour", json!("red")))
            .await
            .error
            .is_some()
    );
}

#[tokio::test]
async fn reduce_motion_is_a_setting() {
    let (r, page) = rig().await;
    let out = run(&page, Op::Refresh).await;
    assert_eq!(out.state["reduce_motion"], false);
    let out = run(&page, Op::SetReduceMotion { on: true }).await;
    assert_eq!(out.error, None);
    assert_eq!(out.state["reduce_motion"], true);
    assert!(r.state.lock().unwrap().settings.ui.reduce_motion);
    assert_eq!(out.state["look"]["gaps_in"], 4, "the look is untouched");
    let out = run(&page, Op::SetReduceMotion { on: false }).await;
    assert_eq!(out.state["reduce_motion"], false);
    assert!(!r.state.lock().unwrap().settings.ui.reduce_motion);
}
