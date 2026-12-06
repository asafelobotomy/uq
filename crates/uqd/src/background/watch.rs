//! Following Hyprland's windows for `RunningApplicationsChanged`: a window opened, closed or
//! took the focus. A burst of events is one call, after [`QUIET`].

use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;

/// How long the socket must be quiet before a burst counts as one change.
pub const QUIET: Duration = Duration::from_millis(400);
const BACKOFF_MAX: Duration = Duration::from_secs(30);

/// Whether an event line is about a window coming, going or taking the focus.
pub fn is_window_event(line: &str) -> bool {
    ["openwindow>>", "closewindow>>", "activewindowv2>>"]
        .iter()
        .any(|p| line.starts_with(p))
}

/// Call `changed` once per burst of window events on the socket at `path`, reconnecting with a
/// growing pause when it goes away. Runs until the task is dropped.
pub async fn follow_windows<F, Fut>(path: PathBuf, changed: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send,
{
    let mut backoff = Duration::from_secs(1);
    loop {
        if let Ok(stream) = UnixStream::connect(&path).await {
            backoff = Duration::from_secs(1);
            let mut lines = BufReader::new(stream).lines();
            let mut pending = false;
            loop {
                let next = if pending {
                    match tokio::time::timeout(QUIET, lines.next_line()).await {
                        Ok(l) => l,
                        Err(_) => {
                            pending = false;
                            changed().await;
                            continue;
                        }
                    }
                } else {
                    lines.next_line().await
                };
                match next {
                    Ok(Some(line)) => pending |= is_window_event(&line),
                    _ => break,
                }
            }
            if pending {
                changed().await;
            }
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(BACKOFF_MAX);
    }
}
