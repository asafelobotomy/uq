use super::*;

const UQPORTAL: &str =
    "[D-BUS Service]\nName=org.freedesktop.FileManager1\nExec=/usr/bin/uqportal --daemon\n";
const DOLPHIN: &str =
    "[D-BUS Service]\nName=org.freedesktop.FileManager1\nExec=/usr/bin/dolphin --daemon\n";
const NAUTILUS: &str = "[D-BUS Service]\nName=org.freedesktop.FileManager1\nExec=/usr/bin/nautilus --gapplication-service\nSystemdService=dbus-org.freedesktop.FileManager1.service\n";

struct Rig {
    _d: tempfile::TempDir,
    w: Where,
}

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// uQportal and Dolphin installed (their real file names), the default for folders `default`.
fn rig(default: Option<&str>) -> Rig {
    let d = tempfile::tempdir().unwrap();
    let r = d.path();
    let sys = r.join("usr/share/dbus-1/services");
    write(
        &sys.join("io.github.asafelobotomy.uqportal.FileManager1.service"),
        UQPORTAL,
    );
    write(&sys.join("org.kde.dolphin.FileManager1.service"), DOLPHIN);
    write(
        &sys.join("org.unrelated.service"),
        "[D-BUS Service]\nName=org.unrelated\nExec=/usr/bin/x\n",
    );
    let apps = r.join("usr/share/applications");
    write(
        &apps.join("org.kde.dolphin.desktop"),
        "[Desktop Entry]\nType=Application\nExec=dolphin %u\n",
    );
    write(
        &apps.join("io.github.asafelobotomy.uqportal.files.desktop"),
        "[Desktop Entry]\nType=Application\nExec=/usr/bin/uqportal %U\n",
    );
    write(
        &apps.join("org.kde.kate.desktop"),
        "[Desktop Entry]\nType=Application\nExec=kate %U\n",
    );
    let list = r.join("config/mimeapps.list");
    let text = default.map_or(String::new(), |id| {
        format!("[Default Applications]\ninode/directory={id};\n")
    });
    write(&list, &text);
    let w = Where {
        user_dir: r.join("data/dbus-1/services"),
        system_dirs: vec![sys],
        app_dirs: vec![r.join("data/applications"), apps],
        user_list: list,
        system_lists: vec![],
    };
    Rig { _d: d, w }
}

fn user_file(w: &Where) -> Option<String> {
    std::fs::read_to_string(w.user_dir.join(FILE_NAME)).ok()
}

#[test]
fn the_default_for_folders_answers() {
    let r = rig(Some("org.kde.dolphin.desktop"));
    assert_eq!(
        sync(&r.w).unwrap(),
        Outcome::Wrote("/usr/bin/dolphin --daemon".into())
    );
    let text = user_file(&r.w).unwrap();
    assert!(text.starts_with(MARK));
    assert_eq!(parse_service(&text).unwrap().1, "/usr/bin/dolphin --daemon");
    // Again: nothing to do.
    assert_eq!(sync(&r.w).unwrap(), Outcome::Unchanged);
}

#[test]
fn a_change_of_default_follows_and_a_non_file_manager_hands_back_to_the_bus() {
    let r = rig(Some("io.github.asafelobotomy.uqportal.files.desktop"));
    assert_eq!(
        sync(&r.w).unwrap(),
        Outcome::Wrote("/usr/bin/uqportal --daemon".into())
    );
    write(
        &r.w.user_list,
        "[Default Applications]\ninode/directory=org.kde.dolphin.desktop;\n",
    );
    assert_eq!(
        sync(&r.w).unwrap(),
        Outcome::Wrote("/usr/bin/dolphin --daemon".into())
    );
    write(
        &r.w.user_list,
        "[Default Applications]\ninode/directory=org.kde.kate.desktop;\n",
    );
    assert_eq!(sync(&r.w).unwrap(), Outcome::Removed);
    assert!(user_file(&r.w).is_none());
    assert_eq!(sync(&r.w).unwrap(), Outcome::Unchanged);
}

#[test]
fn with_no_default_dolphin_answers_as_for_uqs_own_show_in_folder() {
    let r = rig(None);
    assert_eq!(
        sync(&r.w).unwrap(),
        Outcome::Wrote("/usr/bin/dolphin --daemon".into())
    );
    // Without Dolphin the bus decides.
    let r = rig(None);
    std::fs::remove_file(r.w.system_dirs[0].join("org.kde.dolphin.FileManager1.service")).unwrap();
    assert_eq!(sync(&r.w).unwrap(), Outcome::Unchanged);
}

#[test]
fn a_default_that_is_no_file_manager_writes_nothing() {
    let r = rig(Some("org.kde.kate.desktop"));
    assert_eq!(sync(&r.w).unwrap(), Outcome::Unchanged);
    assert!(user_file(&r.w).is_none());
    let r = rig(Some("gone.desktop"));
    assert_eq!(sync(&r.w).unwrap(), Outcome::Unchanged);
}

#[test]
fn the_persons_own_file_is_left_alone() {
    let r = rig(Some("org.kde.dolphin.desktop"));
    write(&r.w.user_dir.join(FILE_NAME), UQPORTAL);
    assert_eq!(sync(&r.w).unwrap(), Outcome::Theirs);
    assert_eq!(user_file(&r.w).unwrap(), UQPORTAL);
    // Under another name too.
    let r = rig(Some("org.kde.dolphin.desktop"));
    write(&r.w.user_dir.join("mine.service"), UQPORTAL);
    assert_eq!(sync(&r.w).unwrap(), Outcome::Theirs);
    assert!(user_file(&r.w).is_none());
}

#[test]
fn systemd_activation_is_kept() {
    let p = vec![(
        PathBuf::from("n"),
        parse_service(NAUTILUS).unwrap().1,
        parse_service(NAUTILUS).unwrap().2,
    )];
    let text = plan("nautilus", &p).unwrap();
    assert!(text.contains("SystemdService=dbus-org.freedesktop.FileManager1.service\n"));
    assert!(plan("dolphin", &p).is_none());
}

#[test]
fn program_keys() {
    assert_eq!(program_key("dolphin %u").as_deref(), Some("dolphin"));
    assert_eq!(
        program_key("/usr/bin/dolphin --daemon").as_deref(),
        Some("dolphin")
    );
    assert_eq!(
        program_key("env QT_X=1 nautilus --new-window %U").as_deref(),
        Some("nautilus")
    );
    assert_eq!(
        program_key(
            "/usr/bin/flatpak run --branch=stable --command=nautilus org.gnome.Nautilus %U"
        )
        .as_deref(),
        Some("flatpak:org.gnome.Nautilus")
    );
    assert_ne!(
        program_key("flatpak run org.gnome.Nautilus"),
        program_key("flatpak run org.kde.dolphin")
    );
    assert_eq!(program_key(""), None);
}

#[test]
fn providers_come_in_bus_order() {
    let r = rig(None);
    let p = providers(&r.w.system_dirs);
    let names: Vec<_> = p
        .iter()
        .map(|(f, _, _)| f.file_name().unwrap().to_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "io.github.asafelobotomy.uqportal.FileManager1.service",
            "org.kde.dolphin.FileManager1.service"
        ]
    );
}
