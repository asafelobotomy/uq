use super::*;

#[test]
fn the_terminal_panel_is_hidden_without_konsole_and_shown_with_it() {
    let hidden = with_terminal_panel("[General]\nx=1\n", false).unwrap();
    assert_eq!(
        hidden,
        "[General]\nx=1\n\n[KDE Action Restrictions]\naction/show_terminal_panel=false\n"
    );
    assert_eq!(with_terminal_panel(&hidden, false), None);
    assert_eq!(
        with_terminal_panel(&hidden, true).as_deref(),
        Some("[General]\nx=1\n")
    );
    assert_eq!(
        with_terminal_panel("", false).as_deref(),
        Some("[KDE Action Restrictions]\naction/show_terminal_panel=false\n")
    );
    assert_eq!(with_terminal_panel("", true), None);
}

#[test]
fn a_users_restrictions_are_kept() {
    let theirs = "[KDE Action Restrictions]\naction/show_terminal_panel=true\nshell_access=false\n";
    assert_eq!(with_terminal_panel(theirs, false), None);
    assert_eq!(with_terminal_panel(theirs, true), None);
    // Only uQ's line goes when Konsole arrives; the group's other keys stay.
    let both = "[KDE Action Restrictions]\naction/show_terminal_panel=false\nshell_access=false\n";
    assert_eq!(
        with_terminal_panel(both, true).as_deref(),
        Some("[KDE Action Restrictions]\nshell_access=false\n")
    );
}

const PLACES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE xbel>
<xbel xmlns:bookmark="http://www.freedesktop.org/standards/desktop-bookmarks">
 <bookmark href="file:///home/me">
  <title>Home</title>
 </bookmark>
 <bookmark href="file:///home/me/Pictures">
  <title>Pictures</title>
 </bookmark>
 <bookmark href="remote:/">
  <title>Network</title>
 </bookmark>
</xbel>
"#;

#[test]
fn screenshots_goes_under_pictures_once() {
    let pics = Path::new("/home/me/Pictures");
    let shots = pics.join("Screenshots");
    let new = with_screenshots_place(PLACES, pics, &shots).unwrap();
    let at = new.find("file:///home/me/Pictures/Screenshots").unwrap();
    assert!(new.find("file:///home/me/Pictures\"").unwrap() < at);
    assert!(at < new.find("remote:/").unwrap());
    assert!(new.contains("<title>Screenshots</title>"));
    assert_eq!(with_screenshots_place(&new, pics, &shots), None);
}

#[test]
fn screenshots_without_a_pictures_place_goes_before_network() {
    let no_pics = PLACES.replace("file:///home/me/Pictures", "file:///home/me/Bilder");
    let pics = Path::new("/home/me/Pictures");
    let new = with_screenshots_place(&no_pics, pics, &pics.join("Screenshots")).unwrap();
    assert!(new.find("Screenshots").unwrap() < new.find("remote:/").unwrap());
    assert!(new.find("Bilder").unwrap() < new.find("Screenshots").unwrap());
    // Not a places file: left alone.
    assert_eq!(
        with_screenshots_place("junk", pics, &pics.join("Screenshots")),
        None
    );
}

#[test]
fn urls_are_encoded_like_kde_writes_them() {
    assert_eq!(
        file_url(Path::new("/home/me/My Pictures")),
        "file:///home/me/My%20Pictures"
    );
}

#[test]
fn the_pictures_folder_comes_from_user_dirs() {
    let t = tempfile::tempdir().unwrap();
    let home = t.path().join("home");
    let conf = t.path().join("config");
    assert_eq!(pictures_dir(&conf, &home), home.join("Pictures"));
    std::fs::create_dir_all(&conf).unwrap();
    std::fs::write(
        conf.join("user-dirs.dirs"),
        "XDG_PICTURES_DIR=\"$HOME/Bilder\"\n",
    )
    .unwrap();
    assert_eq!(pictures_dir(&conf, &home), home.join("Bilder"));
}

#[test]
fn the_place_is_added_once_and_a_removed_one_stays_removed() {
    let t = tempfile::tempdir().unwrap();
    let p = Paths::under(t.path());
    let places = p.startup.data_home.join("user-places.xbel");
    let shots = p.startup.home.join("Pictures/Screenshots");
    // No places file yet (Dolphin hasn't run): nothing happens and nothing is recorded.
    std::fs::create_dir_all(&shots).unwrap();
    assert!(!add_screenshots_place(&p).unwrap());
    let home = p.startup.home.display().to_string();
    std::fs::create_dir_all(&p.startup.data_home).unwrap();
    std::fs::write(&places, PLACES.replace("/home/me", &home)).unwrap();
    assert!(add_screenshots_place(&p).unwrap());
    assert!(
        std::fs::read_to_string(&places)
            .unwrap()
            .contains("Screenshots")
    );
    // The user removes it in Dolphin: uQ doesn't put it back.
    std::fs::write(&places, PLACES.replace("/home/me", &home)).unwrap();
    assert!(!add_screenshots_place(&p).unwrap());
    assert!(
        !std::fs::read_to_string(&places)
            .unwrap()
            .contains("Screenshots")
    );
}
