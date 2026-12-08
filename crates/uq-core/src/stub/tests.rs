use super::*;
use std::fs;
use std::path::Path;

#[test]
fn stub_loads_base_generated_user_in_order() {
    let p = Paths::under(Path::new("/r"));
    assert_eq!(
        stub_contents(&p),
        "-- uQ. base.lua runs with dofile, not require, so a uq package update doesn't reload Hyprland halfway.\n\
         local uq_ok, uq_err = pcall(dofile, \"/r/share/hypr/base.lua\")\n\
         require(\"./uq/generated.lua\")\n\
         require(\"./uq/user.lua\")\n\
         if not uq_ok then error(\"uQ's base config didn't load (\" .. \"/r/share/hypr/base.lua\" .. \"): \" .. tostring(uq_err), 0) end\n"
    );
    // uq-session looks for this line to tell a uQ hyprland.lua from the user's own.
    assert!(stub_contents(&p).contains("require(\"./uq/generated.lua\")\n"));
}

#[test]
fn old_stub_is_upgraded_and_others_are_not() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    assert!(!upgrade_stub(&p).unwrap(), "no file: nothing to do");
    fs::create_dir_all(&p.hypr_dir).unwrap();
    fs::write(&p.main_lua, old_stub_contents(&p)).unwrap();
    assert!(upgrade_stub(&p).unwrap());
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), stub_contents(&p));
    assert!(!upgrade_stub(&p).unwrap(), "already current");
    let edited = format!("{}-- mine\n", old_stub_contents(&p));
    fs::write(&p.main_lua, &edited).unwrap();
    assert!(!upgrade_stub(&p).unwrap());
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), edited);
}

#[test]
fn setup_replaces_the_old_stub() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    fs::create_dir_all(&p.hypr_dir).unwrap();
    fs::write(&p.main_lua, old_stub_contents(&p)).unwrap();
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::Installed);
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), stub_contents(&p));
}

#[test]
fn installs_when_absent() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::Installed);
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), stub_contents(&p));
}

#[test]
fn leaves_existing_config_alone() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    fs::create_dir_all(&p.hypr_dir).unwrap();
    fs::write(&p.main_lua, "-- mine\n").unwrap();
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::AlreadyPresent);
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), "-- mine\n");
}

#[test]
fn consumer_files_point_at_theme_dir() {
    let p = Paths::under(Path::new("/r"));
    let files = consumer_files(&p, QtStyle::Fusion);
    let get = |rel: &str| {
        files
            .iter()
            .find(|(path, _)| path.ends_with(rel))
            .map(|(_, line)| line.clone())
            .unwrap_or_else(|| panic!("no {rel}"))
    };
    assert_eq!(
        get("gtk-4.0/gtk.css"),
        "@import url(\"file:///r/state/uq/theme/gtk-4.0/gtk.css\");\n"
    );
    assert_eq!(
        get("gtk-3.0/gtk.css"),
        "@import url(\"file:///r/state/uq/theme/gtk-3.0/gtk.css\");\n"
    );
    assert!(
        get("qt6ct/qt6ct.conf")
            .contains("color_scheme_path=/r/state/uq/theme/qt6ct/colors/uq.conf")
    );
    assert!(get("qt6ct/qt6ct.conf").contains("custom_palette=true"));
    assert_eq!(
        get("kitty/kitty.conf"),
        "include /r/state/uq/theme/terminal/kitty.conf\n"
    );
    assert!(get("foot/foot.ini").contains("include=/r/state/uq/theme/terminal/foot.ini"));
    assert!(
        get("alacritty/alacritty.toml").contains("\"/r/state/uq/theme/terminal/alacritty.toml\"")
    );
    assert!(files.iter().all(|(path, _)| path.starts_with("/r/config")));
}

#[test]
fn install_consumers_creates_missing_and_keeps_existing() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    let kitty = p.hypr_dir.parent().unwrap().join("kitty/kitty.conf");
    fs::create_dir_all(kitty.parent().unwrap()).unwrap();
    fs::write(&kitty, "font_size 12\n").unwrap();
    let foot = p.hypr_dir.parent().unwrap().join("foot/foot.ini");
    let foot_line = consumer_files(&p, QtStyle::Fusion)
        .into_iter()
        .find(|(f, _)| *f == foot)
        .unwrap()
        .1;
    fs::create_dir_all(foot.parent().unwrap()).unwrap();
    fs::write(&foot, format!("# mine\n{foot_line}")).unwrap();

    let results = install_consumers(&p, QtStyle::Fusion).unwrap();
    let outcome = |f: &Path| results.iter().find(|(path, _)| path == f).unwrap().1;
    assert_eq!(outcome(&kitty), StubOutcome::AlreadyPresent);
    assert_eq!(fs::read_to_string(&kitty).unwrap(), "font_size 12\n");
    assert_eq!(
        outcome(&foot),
        StubOutcome::Installed,
        "existing file already includes uQ"
    );
    for (path, content) in consumer_files(&p, QtStyle::Fusion) {
        if path != kitty && path != foot {
            assert_eq!(fs::read_to_string(&path).unwrap(), content, "{path:?}");
        }
    }
}

const STOCK: &str = "-- Hyprland default config\nlocal terminal = \"kitty\"\nhl.config({ autogenerated = true }) -- remove this line to remove the warning\nhl.bind(\"SUPER + Q\", hl.exec_cmd(terminal))\n";

fn with_stock(dir: &Path, existing: &str) -> Paths {
    let p = Paths::under(dir);
    fs::create_dir_all(p.hypr_default.parent().unwrap()).unwrap();
    fs::write(&p.hypr_default, STOCK).unwrap();
    fs::create_dir_all(&p.hypr_dir).unwrap();
    fs::write(&p.main_lua, existing).unwrap();
    p
}

#[test]
fn replaces_the_stock_config_and_keeps_a_copy() {
    let stripped: String = STOCK
        .lines()
        .filter(|l| !l.contains("autogenerated"))
        .map(|l| format!("{l}\n"))
        .collect();
    for existing in [STOCK.to_string(), stripped] {
        let dir = tempfile::tempdir().unwrap();
        let p = with_stock(dir.path(), &existing);
        assert_eq!(install_stub(&p).unwrap(), StubOutcome::Installed);
        assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), stub_contents(&p));
        assert_eq!(fs::read_to_string(stock_backup(&p)).unwrap(), existing);
    }
}

#[test]
fn an_edited_stock_config_is_the_users() {
    let dir = tempfile::tempdir().unwrap();
    let edited = STOCK.replace("kitty", "foot");
    let p = with_stock(dir.path(), &edited);
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::AlreadyPresent);
    assert_eq!(fs::read_to_string(&p.main_lua).unwrap(), edited);
    assert!(!stock_backup(&p).exists());
}

#[test]
fn no_stock_file_means_any_config_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    fs::create_dir_all(&p.hypr_dir).unwrap();
    fs::write(&p.main_lua, "").unwrap();
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::AlreadyPresent);
}

#[test]
fn existing_uq_stub_counts_as_installed() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    install_stub(&p).unwrap();
    assert_eq!(install_stub(&p).unwrap(), StubOutcome::Installed);
}

#[test]
fn qt6ct_style_follows_the_chosen_style() {
    let p = Paths::under(Path::new("/r"));
    let qt = |k| {
        consumer_files(&p, k)
            .into_iter()
            .find(|(f, _)| f.ends_with("qt6ct/qt6ct.conf"))
            .unwrap()
            .1
    };
    assert!(qt(QtStyle::Uq).contains("style=uq\n"));
    assert!(qt(QtStyle::Fusion).contains("style=Fusion\n"));
    assert!(
        consumer_files(&p, QtStyle::Uq)
            .iter()
            .all(|(f, _)| !f.to_string_lossy().contains("Kvantum"))
    );
}

fn qt6ct(p: &Paths, style: QtStyle) -> (std::path::PathBuf, String) {
    consumer_files(p, style)
        .into_iter()
        .find(|(f, _)| f.ends_with("qt6ct/qt6ct.conf"))
        .unwrap()
}

#[test]
fn untouched_older_qt6ct_moves_to_uqs_style() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    let (path, fusion) = qt6ct(&p, QtStyle::Fusion);
    // What 0.2 (Fusion) and 0.3 (Kvantum) wrote, untouched since.
    for old in [
        fusion.clone(),
        fusion.replace("style=Fusion", "style=kvantum"),
    ] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &old).unwrap();
        let r = install_consumers(&p, QtStyle::Uq).unwrap();
        assert_eq!(
            r.iter().find(|(f, _)| *f == path).unwrap().1,
            StubOutcome::Installed
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), qt6ct(&p, QtStyle::Uq).1);
    }
}

#[test]
fn edited_qt6ct_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    let (path, fusion) = qt6ct(&p, QtStyle::Fusion);
    let kvantum = fusion.replace("style=Fusion", "style=kvantum");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for edited in [
        format!("{fusion}icon_theme=Papirus\n"),
        format!("{kvantum}icon_theme=Papirus\n"),
    ] {
        fs::write(&path, &edited).unwrap();
        let r = install_consumers(&p, QtStyle::Uq).unwrap();
        assert_eq!(
            r.iter().find(|(f, _)| *f == path).unwrap().1,
            StubOutcome::AlreadyPresent,
            "a file the user changed is left to reclaim"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
    }
}

#[test]
fn kvantum_setup_is_retired() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    let kvdir = p.hypr_dir.parent().unwrap().join("Kvantum");
    let link = kvdir.join("uq");
    let conf = kvdir.join("kvantum.kvconfig");
    fs::create_dir_all(&kvdir).unwrap();
    std::os::unix::fs::symlink(p.theme_dir.join("Kvantum/uq"), &link).unwrap();
    fs::write(&conf, "[General]\ntheme=uq\n").unwrap();
    assert_eq!(
        retire_kvantum(&p).unwrap(),
        vec![link.clone(), conf.clone()]
    );
    assert!(fs::symlink_metadata(&link).is_err() && !conf.exists());
    assert!(retire_kvantum(&p).unwrap().is_empty(), "second run");

    // The user's own kvconfig comes back from the copy uQ took when it wrote over it.
    fs::write(&conf, "[General]\ntheme=uq\n#mine\n").unwrap();
    fs::write(
        kvdir.join("kvantum.kvconfig.before-uq"),
        "[General]\ntheme=KvArc\n",
    )
    .unwrap();
    assert_eq!(retire_kvantum(&p).unwrap(), vec![conf.clone()]);
    assert_eq!(
        fs::read_to_string(&conf).unwrap(),
        "[General]\ntheme=KvArc\n"
    );
    assert!(!kvdir.join("kvantum.kvconfig.before-uq").exists());
}

#[test]
fn others_kvantum_setup_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::under(dir.path());
    let kvdir = p.hypr_dir.parent().unwrap().join("Kvantum");
    let link = kvdir.join("uq");
    let conf = kvdir.join("kvantum.kvconfig");
    fs::create_dir_all(&kvdir).unwrap();
    std::os::unix::fs::symlink("/elsewhere/uq", &link).unwrap();
    fs::write(&conf, "[General]\ntheme=KvArc\n").unwrap();
    assert!(retire_kvantum(&p).unwrap().is_empty());
    fs::remove_file(&link).unwrap();
    fs::create_dir(&link).unwrap();
    fs::write(&conf, "[General]\ntheme=uq\n#edited\n").unwrap();
    assert!(retire_kvantum(&p).unwrap().is_empty());
    assert!(link.is_dir());
    assert_eq!(
        fs::read_to_string(&conf).unwrap(),
        "[General]\ntheme=uq\n#edited\n"
    );
    // Nothing there at all.
    let empty = tempfile::tempdir().unwrap();
    assert!(
        retire_kvantum(&Paths::under(empty.path()))
            .unwrap()
            .is_empty()
    );
}
