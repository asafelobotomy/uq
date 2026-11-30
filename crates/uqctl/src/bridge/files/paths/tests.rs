use super::*;
use std::fs;

fn home() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let r = d.path();
    for dir in [
        "Documents/Taxes",
        "Downloads",
        "docs",
        ".config/uq",
        "Music",
    ] {
        fs::create_dir_all(r.join(dir)).unwrap();
    }
    for f in [
        "Documents/cv-final.odt",
        "Documents/Taxes/return.pdf",
        "Documents/.secret",
        "notes.md",
        "Doc.txt",
        ".bashrc",
    ] {
        fs::write(r.join(f), "x").unwrap();
    }
    std::os::unix::fs::symlink(r.join("Documents"), r.join("Docs-link")).unwrap();
    std::os::unix::fs::symlink(r.join("nowhere"), r.join("Dangling")).unwrap();
    d
}

fn titles(q: &str, h: &Path) -> Vec<String> {
    let t = parse(q, h).unwrap_or_else(|| panic!("{q} is a path"));
    rows(&t, "").into_iter().map(|r| r.title).collect()
}

#[test]
fn what_counts_as_a_path() {
    let d = home();
    let h = d.path();
    for q in [
        "~",
        "~/",
        "~/Doc",
        "$HOME/Doc",
        "/",
        "/etc/fstab",
        "Documents/",
        "Documents/cv",
    ] {
        assert!(parse(q, h).is_some(), "{q}");
    }
    for q in [
        "",
        "firefox",
        "tax return",
        "~user",
        "github.com/a/b",
        "https://example.com/x",
        "nothere/x",
        "./x",
        "../x",
        "a\0/b",
        "notes.md/x",
    ] {
        assert_eq!(parse(q, h), None, "{q}");
    }
    assert!(parse("~/x", h).unwrap().explicit);
    assert!(!parse("Documents/x", h).unwrap().explicit);
    assert_eq!(parse(&format!("/{}", "a".repeat(MAX_LEN)), h), None);
}

#[test]
fn splits_into_folder_and_name() {
    let d = home();
    let h = d.path();
    let t = parse("~/Documents/cv", h).unwrap();
    assert_eq!(
        (t.dir.as_path(), t.prefix.as_str()),
        (h.join("Documents").as_path(), "cv")
    );
    let t = parse("~/Documents/", h).unwrap();
    assert_eq!(
        (t.dir.as_path(), t.prefix.as_str()),
        (h.join("Documents").as_path(), "")
    );
    let t = parse("/usr/../etc/./fst", h).unwrap();
    assert_eq!(
        (t.dir.as_path(), t.prefix.as_str()),
        (Path::new("/etc"), "fst")
    );
    assert_eq!(parse("/../..", h).unwrap().dir, Path::new("/"));
    let t = parse("file:///etc/my%20file", h).unwrap();
    assert_eq!(
        (t.dir.as_path(), t.prefix.as_str()),
        (Path::new("/etc"), "my file")
    );
}

#[test]
fn a_folder_lists_itself_then_its_entries_folders_first() {
    let d = home();
    assert_eq!(
        titles("~/Documents/", d.path()),
        [
            "~/Documents/",
            "~/Documents/Taxes/",
            "~/Documents/cv-final.odt"
        ]
    );
    // Under home without the ~, and through a link.
    assert_eq!(
        titles("Documents/", d.path()),
        titles("~/Documents/", d.path())
    );
    assert_eq!(
        titles("~/Docs-link/", d.path()),
        [
            "~/Docs-link/",
            "~/Docs-link/Taxes/",
            "~/Docs-link/cv-final.odt"
        ]
    );
    assert_eq!(titles("~/Nope/", d.path()), Vec::<String>::new());
    assert_eq!(titles("~/notes.md/", d.path()), Vec::<String>::new());
}

#[test]
fn completions_fit_what_is_typed_best_first() {
    let d = home();
    // Starts with it, then in another case, then holds it; folders before files in each.
    assert_eq!(
        titles("~/Doc", d.path()),
        ["~/Docs-link/", "~/Documents/", "~/Doc.txt", "~/docs/"]
    );
    assert_eq!(titles("~/ownl", d.path()), ["~/Downloads/"]);
    assert_eq!(titles("~/zzz", d.path()), Vec::<String>::new());
    // A dangling link is left out.
    assert_eq!(titles("~/Dang", d.path()), Vec::<String>::new());
}

#[test]
fn an_existing_path_is_the_top_hit() {
    let d = home();
    let t = parse("~/Documents", d.path()).unwrap();
    let r = rows(&t, "Dolphin");
    assert_eq!(r[0].title, "~/Documents/");
    assert_eq!(r[0].id, d.path().join("Documents").to_str().unwrap());
    assert_eq!(r[0].score, 1.0);
    assert_eq!(r[0].subtitle, "Folder, opens in Dolphin");
    assert_eq!(r[0].icon, "folder");
    let t = parse("~/Documents/cv-final.odt", d.path()).unwrap();
    let r = rows(&t, "Dolphin");
    assert_eq!(
        (r.len(), r[0].score, r[0].subtitle.as_str()),
        (1, 1.0, "Document")
    );
    // A completion is not: it ranks under an app's name.
    let t = parse("~/Docu", d.path()).unwrap();
    assert!(rows(&t, "")[0].score < 0.85);
}

#[test]
fn hidden_entries_need_a_dot() {
    let d = home();
    assert!(!titles("~/", d.path()).iter().any(|t| t.contains("/.")));
    assert_eq!(titles("~/.", d.path()), ["~/.config/", "~/.bashrc"]);
    assert_eq!(titles("~/Documents/.s", d.path()), ["~/Documents/.secret"]);
}

#[test]
fn outside_home_is_written_in_full_and_rows_are_capped() {
    let d = home();
    let other = tempfile::tempdir().unwrap();
    for i in 0..30 {
        fs::write(other.path().join(format!("f{i:02}")), "x").unwrap();
    }
    let q = format!("{}/", other.path().display());
    let got = titles(&q, d.path());
    assert_eq!(got.len(), MAX_ROWS);
    assert_eq!(got[0], q);
    assert_eq!(got[1], format!("{q}f00"));
    // Each title, typed back, is that row again.
    for t in titles("~/Doc", d.path()) {
        assert_eq!(titles(&t, d.path())[0], t);
    }
}
