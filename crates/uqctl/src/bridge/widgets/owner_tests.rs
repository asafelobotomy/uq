//! One filtered `NameOwnerChanged` watch per tracked name, kept in step with `owners`.

use super::*;
use uq_core::test_bus::{connect, private_bus};

const A: &str = "org.example.A1";
const B: &str = "org.example.B1";

fn widgets_on(addr: &str) -> (Arc<Widgets>, mpsc::Receiver<Outbound>) {
    let (tx, rx) = mpsc::channel(64);
    let none = PathBuf::from("/nonexistent");
    let w = Widgets::new(
        tx,
        CancellationToken::new(),
        none.clone(),
        none,
        Some(addr),
        Some(addr),
    );
    (w, rx)
}

fn track(w: &Widgets, names: &[(Bus, &str)]) {
    lock(&w.inner).owners = names
        .iter()
        .map(|(b, n)| ((*b, n.to_string()), None))
        .collect();
}

fn watches(w: &Widgets) -> HashMap<(Bus, String), AbortHandle> {
    lock(&w.inner).owner_watches.clone()
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn owner_watches_follow_the_tracked_names() {
    let bus = private_bus();
    let (w, _rx) = widgets_on(&bus.address);
    track(
        &w,
        &[(Bus::Session, A), (Bus::Session, B), (Bus::System, A)],
    );
    w.reconcile_owner_watches();
    let first = watches(&w);
    let keys: HashSet<_> = first.keys().cloned().collect();
    let want: HashSet<_> = [(Bus::Session, A), (Bus::Session, B), (Bus::System, A)]
        .map(|(b, n)| (b, n.to_string()))
        .into();
    assert_eq!(keys, want);

    // Reconciling again starts nothing new.
    w.reconcile_owner_watches();
    let again = watches(&w);
    for (k, h) in &first {
        assert_eq!(again[k].id(), h.id(), "{k:?} was restarted");
    }

    // A's watch sees A appear.
    let other = connect(&bus).await;
    other.request_name(A).await.unwrap();
    until("A's owner", || {
        lock(&w.inner)
            .owners
            .get(&(Bus::Session, A.to_string()))
            .is_some_and(Option::is_some)
    })
    .await;

    // B and the system-bus A are no longer tracked: their watches stop; A's is kept.
    track(&w, &[(Bus::Session, A)]);
    w.reconcile_owner_watches();
    let left = watches(&w);
    assert_eq!(left.len(), 1);
    assert_eq!(
        left[&(Bus::Session, A.to_string())].id(),
        first[&(Bus::Session, A.to_string())].id()
    );
    let b = first[&(Bus::Session, B.to_string())].clone();
    let sys_a = first[&(Bus::System, A.to_string())].clone();
    until("dropped watches to end", || {
        b.is_finished() && sys_a.is_finished()
    })
    .await;

    w.stop.cancel();
}

/// Every owner watch in the workspace names what it follows: an unfiltered
/// `NameOwnerChanged` stream on a shared connection queues every client that joins or leaves
/// the bus, and a full queue stalls the whole connection.
#[test]
fn no_unfiltered_owner_watch_is_left() {
    fn walk(dir: &Path, hits: &mut Vec<PathBuf>) {
        let needle = concat!("receive_name_owner_changed", "()");
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    walk(&p, hits);
                }
            } else if p.extension().is_some_and(|x| x == "rs")
                && std::fs::read_to_string(&p).is_ok_and(|s| s.contains(needle))
            {
                hits.push(p);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut hits = Vec::new();
    for top in ["crates", "apps"] {
        walk(&root.join(top), &mut hits);
    }
    assert!(hits.is_empty(), "unfiltered owner watches in {hits:?}");
}
