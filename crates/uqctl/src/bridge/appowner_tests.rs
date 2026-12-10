use super::*;
use std::fs;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("uq-appowner-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("home/applications")).unwrap();
    fs::create_dir_all(d.join("sys")).unwrap();
    d
}

fn entry(extra: &str) -> String {
    format!("[Desktop Entry]\nType=Application\nName=App\nExec=app\n{extra}")
}

fn dirs(d: &Path) -> Dirs {
    Dirs::new(Some(d.join("home/applications")), vec![d.join("sys")])
}

#[test]
fn a_packaged_entry_belongs_to_its_package() {
    let d = dir("pkg");
    fs::write(d.join("sys/firefox.desktop"), entry("")).unwrap();
    fs::write(d.join("sys/org.uq.Settings.desktop"), entry("")).unwrap();
    let sys = d.join("sys");
    let owner = |p: &Path| match p.file_name()?.to_str()? {
        "firefox.desktop" if p.starts_with(&sys) => Some("firefox".to_string()),
        "org.uq.Settings.desktop" => Some("uq".to_string()),
        _ => None,
    };
    assert_eq!(
        owner_of(&dirs(&d), "firefox", None, &owner),
        Owner::Package {
            name: "firefox".into(),
            core: false
        }
    );
    // uQ's own apps are never offered for removal from the menu.
    let core = owner_of(&dirs(&d), "org.uq.Settings", None, &owner);
    assert_eq!(
        core,
        Owner::Package {
            name: "uq".into(),
            core: true
        }
    );
    assert_eq!(core.to_json()["removable"], false);
    assert!(uninstall_argv(&core).is_err());
}

#[test]
fn a_symlink_is_followed_to_the_owned_file() {
    let d = dir("link");
    fs::create_dir_all(d.join("opt")).unwrap();
    fs::write(d.join("opt/real.desktop"), entry("")).unwrap();
    std::os::unix::fs::symlink(d.join("opt/real.desktop"), d.join("sys/thing.desktop")).unwrap();
    let opt = fs::canonicalize(d.join("opt")).unwrap();
    let owner = |p: &Path| p.starts_with(&opt).then(|| "thing-bin".to_string());
    assert_eq!(
        owner_of(&dirs(&d), "thing", None, &owner),
        Owner::Package {
            name: "thing-bin".into(),
            core: false
        }
    );
}

#[test]
fn flatpaks_are_told_apart_by_installation() {
    let d = dir("flatpak");
    let home_fp = d.join("home/flatpak");
    fs::write(
        d.join("sys/org.gimp.GIMP.desktop"),
        entry("X-Flatpak=org.gimp.GIMP\n"),
    )
    .unwrap();
    fs::create_dir_all(home_fp.join("exports")).unwrap();
    fs::write(
        home_fp.join("exports/com.x.Y.desktop"),
        entry("X-Flatpak=com.x.Y\n"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        home_fp.join("exports/com.x.Y.desktop"),
        d.join("home/applications/com.x.Y.desktop"),
    )
    .unwrap();
    let none = |_: &Path| None;
    let sys = owner_of(&dirs(&d), "org.gimp.GIMP", Some(&home_fp), &none);
    assert_eq!(
        sys,
        Owner::Flatpak {
            app: "org.gimp.GIMP".into(),
            user: false
        }
    );
    let (argv, wait) = uninstall_argv(&sys).unwrap();
    assert!(wait);
    assert_eq!(
        argv[..4],
        ["flatpak", "uninstall", "--noninteractive", "--system"]
    );
    assert_eq!(argv.last().unwrap(), "org.gimp.GIMP");
    let home_real = fs::canonicalize(&home_fp).unwrap();
    assert_eq!(
        owner_of(&dirs(&d), "com.x.Y", Some(&home_real), &none),
        Owner::Flatpak {
            app: "com.x.Y".into(),
            user: true
        }
    );
}

#[test]
fn bad_flatpak_ids_and_unowned_launchers_are_not_removable() {
    let d = dir("none");
    fs::write(
        d.join("home/applications/mine.desktop"),
        entry("X-Flatpak=--evil;rm\n"),
    )
    .unwrap();
    let none = |_: &Path| None;
    assert_eq!(owner_of(&dirs(&d), "mine", None, &none), Owner::None);
    assert_eq!(owner_of(&dirs(&d), "missing", None, &none), Owner::None);
    assert_eq!(owner_of(&dirs(&d), "../etc/x", None, &none), Owner::None);
    // A package name pacman can't have is never used.
    let odd = |_: &Path| Some("-Rns".to_string());
    assert_eq!(owner_of(&dirs(&d), "mine", None, &odd), Owner::None);
    assert!(uninstall_argv(&Owner::None).is_err());
}

#[test]
fn a_package_goes_to_bindaru() {
    let (argv, wait) = uninstall_argv(&Owner::Package {
        name: "gimp".into(),
        core: false,
    })
    .unwrap();
    assert_eq!(argv, ["bindaru-gui", "--remove", "gimp"]);
    assert!(!wait);
}

#[test]
fn names_are_checked() {
    assert!(valid_package("lib32-mesa") && valid_package("gtk+") && valid_package("a@b"));
    assert!(
        !valid_package("-x") && !valid_package(".x") && !valid_package("a b") && !valid_package("")
    );
    assert!(valid_flatpak("org.mozilla.firefox") && valid_flatpak("com.github.x_y.Z-1"));
    assert!(!valid_flatpak("firefox") && !valid_flatpak("a..b") && !valid_flatpak("a.b;c"));
}

#[tokio::test]
async fn args_are_checked() {
    assert!(app_owner(&[]).await.is_err());
    assert!(app_owner(&[Value::from(1)]).await.is_err());
    assert!(uninstall(&[Value::from("../x")]).await.is_err());
    let r = app_owner(&[Value::from("no-such-app-anywhere")])
        .await
        .unwrap();
    assert_eq!(r["kind"], "none");
}

#[test]
fn an_app_in_one_of_uqs_boxes_is_removed_through_bindaru() {
    let d = dir("box");
    let exec =
        "Exec=/usr/bin/distrobox-enter  -n uq-ubuntu  --   /usr/bin/google-chrome-stable  %U\n";
    let text = format!("[Desktop Entry]\nType=Application\nName=Google Chrome\n{exec}");
    fs::write(
        d.join("home/applications/uq-ubuntu-google-chrome.desktop"),
        &text,
    )
    .unwrap();
    // A box the user made themselves, and a look-alike name in the system folder: not ours.
    fs::write(
        d.join("home/applications/mybox-gimp.desktop"),
        entry("").replace("Exec=app", "Exec=distrobox-enter -n mybox -- gimp"),
    )
    .unwrap();
    fs::write(d.join("sys/uq-ubuntu-fake.desktop"), &text).unwrap();
    let none = |_: &Path| None;
    let owner = owner_of(&dirs(&d), "uq-ubuntu-google-chrome", None, &none);
    assert_eq!(
        owner,
        Owner::Container {
            entry: "uq-ubuntu-google-chrome.desktop".into()
        }
    );
    assert_eq!(owner.to_json()["kind"], "container");
    let (argv, wait) = uninstall_argv(&owner).unwrap();
    assert_eq!(
        argv.join(" "),
        "bindaru box remove --entry uq-ubuntu-google-chrome.desktop"
    );
    assert!(wait);
    assert_eq!(owner_of(&dirs(&d), "mybox-gimp", None, &none), Owner::None);
    assert_eq!(
        owner_of(&dirs(&d), "uq-ubuntu-fake", None, &none),
        Owner::None
    );
}
