use super::*;
use serde_json::json;

fn write(dir: &Path, v: serde_json::Value) {
    std::fs::write(dir.join(MANIFEST), v.to_string()).unwrap();
}

#[test]
fn load_makes_paths_absolute_and_drops_escapes() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        json!({"version": 1,
        "collections": [{"id": "night", "name": "Night"}, {"id": "../etc", "name": "Bad"}],
        "pictures": [
            {"id": "a", "title": "A", "author": "X", "source": "https://e/a", "license": "CC0 1.0",
             "file": "all/a.jpg", "thumb": "thumbs/a.jpg", "collections": ["night"]},
            {"id": "b", "title": "B", "author": "X", "source": "https://e/b", "license": "CC0 1.0",
             "file": "/etc/passwd", "thumb": "thumbs/b.jpg"},
            {"id": "c", "title": "C", "author": "X", "source": "https://e/c", "license": "CC0 1.0",
             "file": "all/../../c.jpg", "thumb": "thumbs/c.jpg"}
        ]}),
    );
    let m = load(d.path()).unwrap();
    assert_eq!(m.collections.len(), 1);
    assert_eq!(
        m.collections[0].folder,
        d.path().join("night").to_str().unwrap()
    );
    assert_eq!(m.pictures.len(), 1);
    assert_eq!(
        m.pictures[0].file,
        d.path().join("all/a.jpg").to_str().unwrap()
    );
    assert!(load(&d.path().join("missing")).is_none());
}

#[test]
fn every_preset_is_valid_settings() {
    let base = Path::new(DIR);
    for (id, _, _) in PRESETS {
        let rules = preset(id, base).unwrap();
        let mut s = crate::settings::Settings::default();
        s.set_section(
            "wallpaper",
            json!({"outputs": {"*": {"rules": serde_json::to_value(&rules).unwrap()}}}),
        )
        .unwrap_or_else(|e| panic!("{id}: {e}"));
    }
    assert!(preset("nope", base).is_none());
    let tod = preset("time-of-day", base).unwrap();
    assert_eq!(
        tod[3].folder.as_deref(),
        Some(Path::new("/usr/share/uq/wallpapers/night"))
    );
    let south = preset("seasons-south", base).unwrap();
    assert_eq!(
        south[0].folder.as_deref(),
        Some(Path::new("/usr/share/uq/wallpapers/autumn"))
    );
}

#[test]
fn a_collection_can_name_its_own_folder() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        json!({"version": 1,
        "collections": [{"id": "uq", "name": "uQ", "folder": "uq/{theme}"},
                        {"id": "bad", "name": "Bad", "folder": "../x"}],
        "pictures": []}),
    );
    let m = load(d.path()).unwrap();
    assert_eq!(m.collections.len(), 1);
    assert_eq!(
        m.collections[0].folder,
        d.path().join("uq/{theme}").to_str().unwrap()
    );
}

#[test]
fn themed_takes_the_theme_folder_else_graphite() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("uq/matcha-light")).unwrap();
    let base = d.path().to_str().unwrap();
    let p = format!("{base}/uq/{THEME_TOKEN}");
    assert_eq!(
        themed(&p, "matcha", "light"),
        format!("{base}/uq/matcha-light")
    );
    // No folder for this theme, a user theme, or no theme at all: Graphite's, same variant.
    assert_eq!(
        themed(&p, "velvet", "light"),
        format!("{base}/uq/graphite-light")
    );
    assert_eq!(
        themed(&p, "user-mine", "dark"),
        format!("{base}/uq/graphite-dark")
    );
    assert_eq!(themed(&p, "", "odd"), format!("{base}/uq/graphite-dark"));
    assert_eq!(themed("/a/b.jpg", "matcha", "light"), "/a/b.jpg");
}

#[test]
fn active_theme_reads_tokens_json() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(active_theme(d.path()), ("graphite".into(), "dark".into()));
    std::fs::write(
        d.path().join("tokens.json"),
        r#"{"id": "rosewood", "variant": "light"}"#,
    )
    .unwrap();
    assert_eq!(active_theme(d.path()), ("rosewood".into(), "light".into()));
}
