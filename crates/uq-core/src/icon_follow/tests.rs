use super::*;
use std::fs;

fn theme(dir: &Path, name: &str, hidden: bool) {
    fs::create_dir_all(dir.join(name)).unwrap();
    fs::write(
        dir.join(name).join("index.theme"),
        format!("[Icon Theme]\nName={name}\nHidden={hidden}\n"),
    )
    .unwrap();
}

#[test]
fn picks_the_folder_for_the_active_theme() {
    let t = tempfile::tempdir().unwrap();
    let dirs = vec![t.path().to_path_buf()];
    theme(t.path(), "uQ-Ring", false);
    theme(t.path(), "uQ-Ring-matcha-light", true);
    theme(t.path(), "uQ-Ring-graphite-dark", true);
    theme(t.path(), "uQ-Ring-graphite-light", true);
    assert_eq!(
        resolve("uQ-Ring", "matcha", "light", &dirs),
        "uQ-Ring-matcha-light"
    );
    // No folder for a user theme: uQ's packs take their Graphite one, in the right variant.
    assert_eq!(
        resolve("uQ-Ring", "mine", "light", &dirs),
        "uQ-Ring-graphite-light"
    );
    assert_eq!(
        resolve("uQ-Ring", "mine", "dark", &dirs),
        "uQ-Ring-graphite-dark"
    );
}

#[test]
fn other_icon_themes_are_left_as_they_are() {
    let t = tempfile::tempdir().unwrap();
    let dirs = vec![t.path().to_path_buf()];
    theme(t.path(), "Papirus-Dark", false);
    theme(t.path(), "Papirus-graphite-dark", false);
    assert_eq!(
        resolve("Papirus-Dark", "graphite", "dark", &dirs),
        "Papirus-Dark"
    );
    // Any theme may opt in by shipping the folder.
    assert_eq!(
        resolve("Papirus", "graphite", "dark", &dirs),
        "Papirus-graphite-dark"
    );
    assert_eq!(resolve("Nothing", "graphite", "dark", &dirs), "Nothing");
}

#[test]
fn hidden_reads_index_theme() {
    let t = tempfile::tempdir().unwrap();
    theme(t.path(), "a", true);
    theme(t.path(), "b", false);
    assert!(hidden(&t.path().join("a")));
    assert!(!hidden(&t.path().join("b")));
    assert!(!hidden(&t.path().join("missing")));
}

#[test]
fn search_dirs_include_user_and_shared_folders() {
    let d = search_dirs();
    assert!(d.iter().all(|p| p.is_absolute()), "{d:?}");
    let names: Vec<_> = d.iter().filter_map(|p| p.file_name()).collect();
    assert!(
        names.iter().all(|n| *n == "icons" || *n == ".icons"),
        "{d:?}"
    );
}
