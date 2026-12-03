use super::*;

#[test]
fn every_default_is_added_to_an_empty_file() {
    let new = with_defaults("").unwrap();
    for (group, key, value) in DOLPHINRC {
        assert_eq!(value_of(&new, group, key).as_deref(), Some(*value), "{key}");
    }
    assert_eq!(with_defaults(&new), None);
}

#[test]
fn a_key_the_user_set_is_kept() {
    let theirs = "[General]\nShowToolTips=false\nVersion=202\n\n[MainWindow]\nMenuBar=Disabled\n";
    let new = with_defaults(theirs).unwrap();
    assert_eq!(
        value_of(&new, "[General]", "ShowToolTips").as_deref(),
        Some("false")
    );
    assert_eq!(
        value_of(&new, "[General]", "Version").as_deref(),
        Some("202")
    );
    assert_eq!(
        value_of(&new, "[MainWindow]", "MenuBar").as_deref(),
        Some("Disabled")
    );
    assert_eq!(
        value_of(&new, "[General]", "ShowFullPath").as_deref(),
        Some("true")
    );
}

#[test]
fn the_defaults_are_set_once_and_only_with_dolphin_installed() {
    let t = tempfile::tempdir().unwrap();
    let p = Paths::under(t.path());
    let rc = p.startup.config_home.join("dolphinrc");
    let global = global_view_dir(&p.startup.data_home).join(".directory");
    // Without Dolphin nothing is written or recorded.
    assert!(!apply_once(&p, false).unwrap());
    assert!(!rc.exists());
    assert!(apply_once(&p, true).unwrap());
    assert!(
        std::fs::read_to_string(&rc)
            .unwrap()
            .contains("ShowFullPath=true")
    );
    assert_eq!(std::fs::read_to_string(&global).unwrap(), GLOBAL_VIEW);
    // The user turns tooltips off in Dolphin (which drops the key): uQ leaves it off.
    std::fs::write(&rc, "[General]\nShowFullPath=true\n").unwrap();
    std::fs::remove_file(&global).unwrap();
    assert!(!apply_once(&p, true).unwrap());
    assert_eq!(
        std::fs::read_to_string(&rc).unwrap(),
        "[General]\nShowFullPath=true\n"
    );
    assert!(!global.exists());
}

#[test]
fn view_properties_the_user_chose_are_kept() {
    let t = tempfile::tempdir().unwrap();
    let p = Paths::under(t.path());
    let dir = global_view_dir(&p.startup.data_home);
    std::fs::create_dir_all(&dir).unwrap();
    let theirs = "[Dolphin]\nVersion=4\nViewMode=0\n";
    std::fs::write(dir.join(".directory"), theirs).unwrap();
    apply_once(&p, true).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join(".directory")).unwrap(),
        theirs
    );
}

#[test]
fn what_dolphin_writes_on_its_first_run_chooses_nothing() {
    assert!(chooses_nothing(""));
    assert!(chooses_nothing(
        "[Dolphin]\nTimestamp=2026,12,3,0,12,4.006\nVersion=4\n"
    ));
    assert!(!chooses_nothing("[Dolphin]\nVersion=4\nViewMode=0\n"));
    assert!(!chooses_nothing("[Settings]\nHiddenFilesShown=true\n"));
}
