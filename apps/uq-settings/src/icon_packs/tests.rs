use super::*;
use std::fs;

fn theme(root: &Path, name: &str, dirs: &str, icons: &[(&str, &str)]) {
    let t = root.join(name);
    fs::create_dir_all(&t).unwrap();
    fs::write(
        t.join("index.theme"),
        format!("[Icon Theme]\nName={name}\nDirectories={dirs}\n"),
    )
    .unwrap();
    for (dir, icon) in icons {
        fs::create_dir_all(t.join(dir)).unwrap();
        fs::write(t.join(dir).join(icon), "<svg/>").unwrap();
    }
}

#[test]
fn variants_are_the_stem_and_its_dashed_names() {
    assert!(is_variant("Papirus", "Papirus"));
    assert!(is_variant("Papirus", "Papirus-Dark"));
    assert!(is_variant("Colloid", "Colloid-Purple-Light"));
    assert!(!is_variant("Adwaita", "AdwaitaLegacy"));
    assert!(!is_variant("Papirus", "Papirus-"));
    assert!(!is_variant("kora", "Kora"));
}

#[test]
fn preferred_follows_light_and_dark() {
    let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let papirus = v(&["Papirus", "Papirus-Dark", "Papirus-Light"]);
    assert_eq!(
        preferred("Papirus", &papirus, true).as_deref(),
        Some("Papirus-Dark")
    );
    assert_eq!(
        preferred("Papirus", &papirus, false).as_deref(),
        Some("Papirus-Light")
    );
    let breeze = v(&["breeze", "breeze-dark"]);
    assert_eq!(
        preferred("breeze", &breeze, false).as_deref(),
        Some("breeze")
    );
    assert_eq!(
        preferred("breeze", &breeze, true).as_deref(),
        Some("breeze-dark")
    );
    // Only coloured variants: the first one.
    let odd = v(&["Colloid-Purple", "Colloid-Purple-Dark"]);
    assert_eq!(
        preferred("Colloid", &odd, true).as_deref(),
        Some("Colloid-Purple")
    );
    assert_eq!(preferred("Tango", &[], true), None);
}

#[test]
fn gallery_lists_every_pack_and_samples_installed_ones() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    theme(
        a.path(),
        "Tango",
        "16x16/places,32x32/places,scalable/places,scalable/apps",
        &[
            ("16x16/places", "folder.png"),
            ("scalable/places", "folder.svg"),
            ("scalable/places", "user-home.svg"),
            ("scalable/apps", "internet-web-browser.svg"),
        ],
    );
    theme(
        b.path(),
        "Papirus-Dark",
        "48x48/apps",
        &[("48x48/apps", "web-browser.svg")],
    );
    theme(b.path(), "Papirus", "48x48/apps", &[]);
    // A folder without index.theme is not a theme.
    fs::create_dir_all(b.path().join("Qogir")).unwrap();
    let dirs = [
        a.path().to_path_buf(),
        b.path().to_path_buf(),
        a.path().join("missing"),
    ];
    let g = gallery(&dirs, "graphite", true);
    let list = g.as_array().unwrap();
    assert_eq!(list.len(), PACKS.len());
    let get = |id: &str| list.iter().find(|p| p["id"] == id).unwrap().clone();

    let tango = get("tango");
    assert_eq!(tango["cc0"], true);
    assert_eq!(tango["licence"], "Public domain");
    assert_eq!(tango["preferred"], "Tango");
    let s: Vec<String> = serde_json::from_value(tango["samples"].clone()).unwrap();
    assert_eq!(s.len(), 3, "{s:?}");
    assert!(
        s[0].starts_with("file://") && s[0].ends_with("scalable/places/folder.svg"),
        "the sharpest copy: {s:?}"
    );
    assert!(s[2].ends_with("internet-web-browser.svg"));

    let papirus = get("papirus");
    assert_eq!(papirus["variants"], json!(["Papirus", "Papirus-Dark"]));
    assert_eq!(papirus["preferred"], "Papirus-Dark");
    assert_eq!(
        papirus["samples"].as_array().unwrap().len(),
        1,
        "the second name of a sample is tried"
    );

    let qogir = get("qogir");
    assert_eq!(qogir["variants"], json!([]));
    assert_eq!(qogir["preferred"], Value::Null);
    assert_eq!(qogir["cc0"], false);
}

#[test]
fn uqs_packs_and_tango_are_cc0_and_ids_are_bindle_modules() {
    let cc0: Vec<&str> = PACKS.iter().filter(|p| p.cc0).map(|p| p.id).collect();
    assert_eq!(cc0, ["uq-ring", "uq-island", "uq-line", "tango"]);
    for p in PACKS {
        assert_eq!(follows_theme(p), p.id.starts_with("uq-"), "{}", p.id);
    }
    for p in PACKS {
        assert!(valid_theme_name(p.stem), "{}", p.stem);
        assert!(find(p.id).is_some());
    }
    assert_eq!(
        install_args(find("tango").unwrap()),
        ["apply", "--only", "--with", "icons-tango", "--yes"]
    );
    assert!(find("rm -rf").is_none());
}

#[test]
fn uqs_packs_sample_the_folder_for_the_active_theme() {
    let a = tempfile::tempdir().unwrap();
    theme(a.path(), "uQ-Ring", "", &[]);
    for t in ["uQ-Ring-graphite-dark", "uQ-Ring-matcha-light"] {
        theme(
            a.path(),
            t,
            "scalable/places",
            &[("scalable/places", "folder.svg")],
        );
    }
    let dirs = [a.path().to_path_buf()];
    let get = |theme: &str, dark: bool| {
        let g = gallery(&dirs, theme, dark);
        g.as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "uq-ring")
            .unwrap()
            .clone()
    };
    let ring = get("matcha", false);
    assert_eq!(
        ring["preferred"], "uQ-Ring",
        "Settings stores the pack, not a colour"
    );
    let s = ring["samples"][0].as_str().unwrap();
    assert!(s.contains("/uQ-Ring-matcha-light/"), "{s}");
    let s = get("mine", true)["samples"][0].as_str().unwrap().to_owned();
    assert!(s.contains("/uQ-Ring-graphite-dark/"), "a user theme: {s}");
}
