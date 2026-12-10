use super::*;
use std::collections::HashSet;
use std::sync::Mutex as StdMutex;

static ROOT: StdMutex<Option<PathBuf>> = StdMutex::new(None);
static REMOVED: StdMutex<Vec<String>> = StdMutex::new(Vec::new());

fn write(p: &Path, t: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, t).unwrap();
}

fn sources() -> Sources {
    let root = ROOT.lock().unwrap().clone().unwrap();
    Sources {
        pacman_db: root.join("db"),
        root: root.clone(),
        user_apps: root.join("apps"),
        appimage_dirs: vec![root.join("Applications")],
        foreign: Some(HashSet::new()),
        ..Sources::default()
    }
}

fn fake_remove(i: &Install, _: &Sources) -> Result<String, String> {
    REMOVED.lock().unwrap().push(i.id.clone());
    Ok(format!("removed {}", i.id))
}

/// GIMP from Arch's repos and as an AppImage with a launcher.
fn rig() -> (tempfile::TempDir, Dupes) {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    write(
        &r.join("db/gimp-3.0-1/desc"),
        "%NAME%\ngimp\n\n%VERSION%\n3.0-1\n\n%PACKAGER%\nA <a@archlinux.org>\n",
    );
    write(
        &r.join("db/gimp-3.0-1/files"),
        "%FILES%\nusr/share/applications/gimp.desktop\n",
    );
    write(
        &r.join("usr/share/applications/gimp.desktop"),
        "[Desktop Entry]\nType=Application\nName=GIMP\nExec=gimp %U\n",
    );
    let img = r.join("Applications/GIMP-2.10-x86_64.AppImage");
    write(&img, "ELF");
    write(
        &r.join("apps/gimp-appimage.desktop"),
        &format!(
            "[Desktop Entry]\nType=Application\nName=GIMP\nExec=\"{}\" %U\n",
            img.display()
        ),
    );
    *ROOT.lock().unwrap() = Some(r.to_path_buf());
    let d = Dupes::with(r.join("state"), sources, fake_remove);
    (t, d)
}

// One test: the fixtures share ROOT.
#[test]
fn list_set_aside_bring_back_and_remove() {
    let (t, d) = rig();
    let v = d.state();
    assert_eq!(v["groups"].as_array().unwrap().len(), 1, "{v}");
    let g = &v["groups"][0];
    assert_eq!(g["name"], "GIMP");
    assert_eq!(g["copies"][0]["stack"], "repo");
    assert_eq!(g["copies"][0]["best"], true);
    assert_eq!(g["copies"][1]["stack"], "appimage");
    let sig = g["sig"].as_str().unwrap().to_string();

    d.ignore(&sig, true).unwrap();
    let v = d.state();
    assert_eq!(
        (v["groups"].as_array().unwrap().len(), v["ignored"].as_u64()),
        (0, Some(1))
    );
    d.ignore("", false).unwrap();
    assert_eq!(d.state()["groups"].as_array().unwrap().len(), 1);

    let id = g["copies"][1]["id"].as_str().unwrap();
    assert_eq!(d.remove(&sig, id).unwrap(), format!("removed {id}"));
    assert_eq!(REMOVED.lock().unwrap().as_slice(), [id.to_string()]);
    assert!(d.remove("repo:x|flatpak:x", id).is_err());
    assert!(d.remove(&sig, "nope").is_err());

    // The real AppImage removal: the file and its launcher go to the Trash, with notes.
    let src = sources();
    let trash = t.path().join("Trash");
    let file = PathBuf::from(id);
    let launchers = launchers_of(&src.user_apps, &file);
    assert_eq!(launchers.len(), 1);
    trash_into(&trash, &file, "2026-12-10T10:00:00").unwrap();
    assert!(!file.exists());
    assert!(trash.join("files/GIMP-2.10-x86_64.AppImage").exists());
    let note =
        std::fs::read_to_string(trash.join("info/GIMP-2.10-x86_64.AppImage.trashinfo")).unwrap();
    assert!(note.contains("DeletionDate=2026-12-10T10:00:00"), "{note}");
    write(&file, "ELF2");
    trash_into(&trash, &file, "2026-12-10T10:00:01").unwrap();
    assert!(trash.join("files/GIMP-2.10-x86_64.AppImage.2").exists());
}

#[test]
fn encodes_trash_paths() {
    assert_eq!(
        encode(Path::new("/home/u/My App.AppImage")),
        "/home/u/My%20App.AppImage"
    );
}
