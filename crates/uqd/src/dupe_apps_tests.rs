use super::*;
use crate::notify::RecordingNotifier;
use std::collections::HashSet;

fn entry(name: &str, exec: &str) -> String {
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\n")
}

fn write(p: &Path, t: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, t).unwrap();
}

/// A system with GIMP from Arch's repos and as an AppImage, and Krita likewise.
fn rig(root: &Path) -> Sources {
    for (pkg, name) in [("gimp", "GIMP"), ("krita", "Krita")] {
        let db = root.join(format!("db/{pkg}-1.0-1"));
        write(
            &db.join("desc"),
            &format!("%NAME%\n{pkg}\n\n%VERSION%\n1.0-1\n\n%PACKAGER%\nA <a@archlinux.org>\n"),
        );
        write(
            &db.join("files"),
            &format!("%FILES%\nusr/share/applications/{pkg}.desktop\n"),
        );
        write(
            &root.join(format!("usr/share/applications/{pkg}.desktop")),
            &entry(name, pkg),
        );
        write(
            &root.join(format!("home/Applications/{name}-1.1-x86_64.AppImage")),
            "ELF",
        );
    }
    Sources {
        pacman_db: root.join("db"),
        root: root.to_path_buf(),
        appimage_dirs: vec![root.join("home/Applications")],
        foreign: Some(HashSet::new()),
        ..Sources::default()
    }
}

#[tokio::test]
async fn each_group_is_announced_once() {
    let t = tempfile::tempdir().unwrap();
    let src = rig(t.path());
    let state = t.path().join("state");
    let n = RecordingNotifier::default();
    pass(src.clone(), &state, &n).await;
    pass(src.clone(), &state, &n).await;
    let sent = n.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sent[0].0, "GIMP is installed twice");
    assert_eq!(
        sent[0].1,
        "As a package from the repos and an AppImage. Keep the package from the repos: Settings › Problems says why and can remove the others."
    );
    assert_eq!(Record::load(&state).announced.len(), 2);
}

#[tokio::test]
async fn set_aside_groups_stay_quiet_and_gone_ones_are_forgotten() {
    let t = tempfile::tempdir().unwrap();
    let src = rig(t.path());
    let state = t.path().join("state");
    let gimp = "appimage:gimp|repo:gimp".to_string();
    Record {
        ignored: vec![gimp.clone()],
        announced: vec!["repo:old|flatpak:old".into()],
    }
    .save(&state)
    .unwrap();
    let n = RecordingNotifier::default();
    pass(src, &state, &n).await;
    let sent = n.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].0.starts_with("Krita"));
    let rec = Record::load(&state);
    assert_eq!(rec.announced, ["appimage:krita|repo:krita"]);
    assert_eq!(rec.ignored, [gimp]);
}

#[test]
fn many_new_groups_share_one_notification() {
    assert_eq!(and_list(&["a", "b", "c"]), "a, b and c");
    assert_eq!(and_list(&["a"]), "a");
}
