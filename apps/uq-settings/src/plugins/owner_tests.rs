//! Pages that wait for a bus name: one filtered owner watch per name, kept in step with the
//! pages found.

use super::*;
use std::time::Duration;
use uq_core::test_bus::{connect, private_bus};

fn found_waiting_for(names: &[&str]) -> Vec<Found> {
    let tmp = tempfile::tempdir().unwrap();
    for (i, name) in names.iter().enumerate() {
        let d = tmp.path().join(format!("p{i}"));
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("page.toml"),
            format!(
                "id = \"p{i}\"\nname = \"Page {i}\"\nqml = \"Page.qml\"\n\
                 [requires]\nbus_name = \"{name}\"\n"
            ),
        )
        .unwrap();
        fs::write(d.join("Page.qml"), "import QtQuick\nItem {}\n").unwrap();
    }
    scan(tmp.path(), Path::new("/nonexistent")).0
}

fn watched(o: &Owners) -> Vec<String> {
    let mut v: Vec<String> = o.watches.keys().map(|(_, n)| n.clone()).collect();
    v.sort();
    v
}

#[tokio::test]
async fn owner_watches_follow_the_pages() {
    let bus = private_bus();
    let mut owners = Owners {
        session: Some(Some(connect(&bus).await)),
        ..Owners::default()
    };
    let (ping, mut pinged) = tokio::sync::mpsc::channel(1);

    owners
        .follow(
            &found_waiting_for(&["org.example.A1", "org.example.B1"]),
            &ping,
        )
        .await;
    assert_eq!(watched(&owners), ["org.example.A1", "org.example.B1"]);
    let b = owners.watches[&(Bus::Session, "org.example.B1".into())].clone();
    let a_id = owners.watches[&(Bus::Session, "org.example.A1".into())].id();

    // A name nobody waits for doesn't ping; a watched one does.
    let other = connect(&bus).await;
    other.request_name("org.example.Other1").await.unwrap();
    let quiet = tokio::time::timeout(Duration::from_millis(300), pinged.recv()).await;
    assert!(quiet.is_err(), "an unwatched name pinged");
    other.request_name("org.example.A1").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), pinged.recv())
        .await
        .expect("A appearing pings")
        .unwrap();

    // B's page is gone: its watch stops, A's is kept as it was.
    owners
        .follow(&found_waiting_for(&["org.example.A1"]), &ping)
        .await;
    assert_eq!(watched(&owners), ["org.example.A1"]);
    assert_eq!(
        owners.watches[&(Bus::Session, "org.example.A1".into())].id(),
        a_id
    );
    tokio::time::timeout(Duration::from_secs(5), async {
        while !b.is_finished() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("B's watch ends");
}
