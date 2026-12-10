use super::*;
use std::collections::HashSet;
use std::path::Path;

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn entry(name: &str, exec: &str, extra: &str) -> String {
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\nIcon=x\n{extra}")
}

fn package(root: &Path, name: &str, version: &str, packager: &str, desktop: &[(&str, String)]) {
    let db = root
        .join("var/lib/pacman/local")
        .join(format!("{name}-{version}"));
    write(
        &db.join("desc"),
        &format!("%NAME%\n{name}\n\n%VERSION%\n{version}\n\n%PACKAGER%\n{packager}\n\n"),
    );
    let mut files = String::from("%FILES%\nusr/\nusr/share/\nusr/share/applications/\n");
    for (id, text) in desktop {
        files.push_str(&format!("usr/share/applications/{id}.desktop\n"));
        write(
            &root.join(format!("usr/share/applications/{id}.desktop")),
            text,
        );
    }
    write(&db.join("files"), &files);
}

fn flatpak_app(inst: &Path, id: &str, name: &str, version: &str, remote: &str) {
    let active = inst.join("app").join(id).join("current/active");
    write(
        &active.join(format!("export/share/applications/{id}.desktop")),
        &entry(
            name,
            &format!("/usr/bin/flatpak run {id}"),
            &format!("X-Flatpak={id}\n"),
        ),
    );
    write(
        &active.join(format!("files/share/metainfo/{id}.metainfo.xml")),
        &format!(
            "<component><id>{id}</id><releases><release version=\"{version}\" date=\"2026-01-01\"/><release version=\"0.1\"/></releases></component>"
        ),
    );
    write(
        &inst.join(format!("repo/refs/remotes/{remote}/app/{id}/x86_64/stable")),
        "abc",
    );
}

fn sources(root: &Path) -> Sources {
    Sources {
        pacman_db: root.join("var/lib/pacman/local"),
        root: root.to_path_buf(),
        flatpak: vec![
            (root.join("var/lib/flatpak"), false),
            (root.join("home/.local/share/flatpak"), true),
        ],
        snap_desktop: root.join("var/lib/snapd/desktop/applications"),
        snap_root: root.join("snap"),
        user_apps: root.join("home/.local/share/applications"),
        appimage_dirs: vec![root.join("home/Applications")],
        foreign: Some(HashSet::from(["obsidian-bin".to_string()])),
    }
}

const ARCH: &str = "Jan Dev <jan@archlinux.org>";

fn rig() -> (tempfile::TempDir, Sources) {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    // Firefox: Arch repos 130, Flathub (verified) 131.
    package(
        r,
        "firefox",
        "130.0-1",
        ARCH,
        &[(
            "firefox",
            entry(
                "Firefox",
                "/usr/lib/firefox/firefox %u",
                "StartupWMClass=firefox\n",
            ),
        )],
    );
    flatpak_app(
        &r.join("var/lib/flatpak"),
        "org.mozilla.firefox",
        "Firefox",
        "131.0",
        "flathub",
    );
    write(
        &r.join("var/lib/flatpak/appstream/flathub/x86_64/active/appstream.xml"),
        "<components><component><id>org.mozilla.firefox.desktop</id><custom><value key=\"flathub::verification::verified\">true</value></custom><bundle type=\"flatpak\">app/org.mozilla.firefox/x86_64/stable</bundle></component><component><id>md.obsidian.Obsidian</id><bundle type=\"flatpak\">app/md.obsidian.Obsidian/x86_64/stable</bundle></component></components>",
    );
    // Obsidian: AUR 1.5.3, an AppImage 1.6.0 with a launcher, a user Flatpak 1.6.0 (not verified).
    package(
        r,
        "obsidian-bin",
        "1.5.3-1",
        "Unknown Packager",
        &[("obsidian", entry("Obsidian", "/usr/bin/obsidian %U", ""))],
    );
    write(&r.join("home/Applications/Obsidian-1.6.0.AppImage"), "ELF");
    write(
        &r.join("home/.local/share/applications/appimagekit_obsidian.desktop"),
        &entry(
            "Obsidian",
            &format!(
                "\"{}\" %U",
                r.join("home/Applications/Obsidian-1.6.0.AppImage")
                    .display()
            ),
            "",
        ),
    );
    flatpak_app(
        &r.join("home/.local/share/flatpak"),
        "md.obsidian.Obsidian",
        "Obsidian",
        "1.6.0",
        "flathub",
    );
    // reelo: uQ's own, AUR 0.2.0 and an older AppImage.
    package(
        r,
        "reelo-bin",
        "0.2.0-1",
        "Unknown Packager",
        &[("reelo", entry("reelo", "reelo %F", ""))],
    );
    write(
        &r.join("home/Applications/reelo-0.1.9-x86_64.AppImage"),
        "ELF",
    );
    // Only in one stack: not a duplicate. A hidden launcher never counts.
    package(
        r,
        "gimp",
        "2.10-1",
        ARCH,
        &[("gimp", entry("GIMP", "gimp %U", ""))],
    );
    package(
        r,
        "kitty",
        "0.40-1",
        ARCH,
        &[("kitty", entry("kitty", "kitty", "NoDisplay=true\n"))],
    );
    write(&r.join("home/Applications/kitty-0.41.AppImage"), "ELF");
    let mut s = sources(r);
    s.foreign.as_mut().unwrap().insert("reelo-bin".into());
    (t, s)
}

fn by_name<'a>(g: &'a [Group], name: &str) -> &'a Group {
    g.iter()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("no group {name}: {g:#?}"))
}

#[test]
fn finds_apps_installed_from_two_stacks() {
    let (_t, s) = rig();
    let g = scan(&s);
    let names: Vec<&str> = g.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Firefox", "Obsidian", "reelo"], "{g:#?}");
}

#[test]
fn a_verified_newer_flatpak_beats_an_older_repo_package() {
    let (_t, s) = rig();
    let g = scan(&s);
    let ff = by_name(&g, "Firefox");
    assert_eq!(ff.copies[0].install.id, "org.mozilla.firefox");
    assert!(ff.copies[0].best && ff.copies[0].install.verified);
    assert_eq!(ff.copies[0].install.version, "131.0");
    assert_eq!(ff.copies[1].install.stack, Stack::Repo);
    assert!(
        ff.copies[1]
            .why
            .iter()
            .any(|w| w.contains("older version (130.0"))
    );
    assert_eq!(ff.sig, "flatpak:org.mozilla.firefox|repo:firefox");
}

#[test]
fn among_equal_versions_the_sandboxed_flathub_copy_wins() {
    let (_t, s) = rig();
    let g = scan(&s);
    let ob = by_name(&g, "Obsidian");
    let order: Vec<Stack> = ob.copies.iter().map(|c| c.install.stack).collect();
    assert_eq!(
        order,
        [Stack::Flatpak, Stack::AppImage, Stack::Aur],
        "{ob:#?}"
    );
    assert!(ob.copies[0].install.user);
    assert!(!ob.copies[0].install.verified);
    // Both AppImage sightings (launcher and folder) are one copy.
    assert_eq!(ob.copies.len(), 3);
    assert!(ob.sig.contains("appimage:obsidian"));
}

#[test]
fn uqs_own_apps_keep_their_package() {
    let (_t, s) = rig();
    let g = scan(&s);
    let r = by_name(&g, "reelo");
    assert_eq!(r.copies[0].install.id, "reelo-bin");
    assert!(r.copies[0].why[0].contains("uQ's own"));
}

#[test]
fn without_pacman_the_packager_decides() {
    let (_t, mut s) = rig();
    s.foreign = None;
    let all = collect::pacman(&s);
    let ff = all.iter().find(|i| i.id == "firefox").unwrap();
    let ob = all.iter().find(|i| i.id == "obsidian-bin").unwrap();
    assert_eq!((ff.stack, ob.stack), (Stack::Repo, Stack::Aur));
}

#[test]
fn snaps_are_read_with_their_version() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    write(
        &r.join("var/lib/snapd/desktop/applications/spotify_spotify.desktop"),
        &entry("Spotify", "/snap/bin/spotify %U", ""),
    );
    write(
        &r.join("snap/spotify/current/meta/snap.yaml"),
        "name: spotify\nversion: '1.2.3'\n",
    );
    write(&r.join("home/Applications/Spotify-1.2.4.AppImage"), "ELF");
    let g = scan(&sources(r));
    assert_eq!(g.len(), 1);
    // The newer AppImage wins over the older, sandboxed Snap.
    assert_eq!(g[0].copies[0].install.stack, Stack::AppImage);
    assert_eq!(g[0].copies[1].install.stack, Stack::Snap);
    assert_eq!(g[0].copies[1].install.version, "1.2.3");
}

#[test]
fn record_round_trips_and_survives_a_bad_file() {
    let t = tempfile::tempdir().unwrap();
    let rec = Record {
        ignored: vec!["a|b".into()],
        announced: vec!["c|d".into()],
    };
    rec.save(t.path()).unwrap();
    assert_eq!(Record::load(t.path()), rec);
    std::fs::write(Record::path(t.path()), "{").unwrap();
    assert_eq!(Record::load(t.path()), Record::default());
}

#[test]
fn container_apps_count_and_rank_last() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    package(
        r,
        "gimp",
        "3.0-1",
        ARCH,
        &[("gimp", entry("GIMP", "gimp %U", ""))],
    );
    write(
        &r.join("home/.local/share/applications/uq-ubuntu-gimp.desktop"),
        &entry(
            "GIMP (on uq-ubuntu)",
            "/usr/bin/distrobox-enter -n uq-ubuntu -- gimp %U",
            "",
        ),
    );
    let g = scan(&sources(r));
    assert_eq!(g.len(), 1, "{g:#?}");
    let c = &g[0].copies[1];
    assert_eq!(
        (
            c.install.stack,
            c.install.origin.as_str(),
            c.install.name.as_str()
        ),
        (Stack::Container, "uq-ubuntu", "GIMP")
    );
    assert!(
        g[0].sig.contains("container:uq-ubuntu:gimp"),
        "{}",
        g[0].sig
    );
    assert_eq!(
        container::distrobox_exec("distrobox enter fed -- /usr/bin/code --new"),
        Some(("fed".into(), "code".into()))
    );
    assert_eq!(container::distrobox_exec("gimp %U"), None);
}
