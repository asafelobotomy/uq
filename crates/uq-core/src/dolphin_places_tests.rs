use super::*;

fn places_file(home: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE xbel>
<xbel xmlns:bookmark="http://www.freedesktop.org/standards/desktop-bookmarks">
 <bookmark href="file://{home}">
  <title>Home</title>
 </bookmark>
 <bookmark href="file://{home}/Documents">
  <title>Documents</title>
 </bookmark>
 <bookmark href="file://{home}/Pictures">
  <title>Pictures</title>
 </bookmark>
 <bookmark href="remote:/">
  <title>Network</title>
 </bookmark>
 <bookmark href="trash:/">
  <title>Trash</title>
 </bookmark>
 <bookmark href="timeline:/today">
  <title>Modified Today</title>
 </bookmark>
</xbel>
"#
    )
}

fn pos(text: &str, href: &str) -> usize {
    text.find(&format!("href=\"{href}\"")).unwrap()
}

#[test]
fn quick_links_are_added_in_place_once() {
    let t = tempfile::tempdir().unwrap();
    let p = Paths::under(t.path());
    let home = p.startup.home.display().to_string();
    let file = p.startup.data_home.join("user-places.xbel");
    // No places file yet (Dolphin hasn't run): nothing happens and nothing is recorded.
    assert!(!add_once(&p).unwrap());
    for d in ["Videos", "Projects", "Pictures"] {
        std::fs::create_dir_all(p.startup.home.join(d)).unwrap();
    }
    std::fs::create_dir_all(&p.startup.data_home).unwrap();
    std::fs::write(&file, places_file(&home)).unwrap();
    assert!(add_once(&p).unwrap());
    let new = std::fs::read_to_string(&file).unwrap();
    let h = |s: &str| format!("file://{home}{s}");
    assert!(pos(&new, &h("/Pictures")) < pos(&new, &h("/Videos")));
    assert!(pos(&new, &h("/Videos")) < pos(&new, "remote:/"));
    assert!(pos(&new, &h("/Documents")) < pos(&new, &h("/Projects")));
    assert!(pos(&new, &h("/Projects")) < pos(&new, &h("/Pictures")));
    assert!(pos(&new, "trash:/") < pos(&new, "file:///"));
    assert!(pos(&new, "recentlyused:/files") < pos(&new, "recentlyused:/locations"));
    assert!(pos(&new, "recentlyused:/locations") < pos(&new, "timeline:/today"));
    assert!(new.contains("<title>Recent Files</title>"));
    // The user removes them in Dolphin: uQ doesn't put them back.
    std::fs::write(&file, places_file(&home)).unwrap();
    assert!(!add_once(&p).unwrap());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), places_file(&home));
}

#[test]
fn missing_folders_and_existing_places_are_left_alone() {
    let t = tempfile::tempdir().unwrap();
    let p = Paths::under(t.path());
    let home = p.startup.home.display().to_string();
    // No Videos or Projects folder; Root already there (perhaps hidden by the user).
    let with_root = places_file(&home).replace(
        "</xbel>",
        " <bookmark href=\"file:///\">\n  <title>Root</title>\n </bookmark>\n</xbel>",
    );
    let file = p.startup.data_home.join("user-places.xbel");
    std::fs::create_dir_all(&p.startup.data_home).unwrap();
    std::fs::write(&file, &with_root).unwrap();
    add_once(&p).unwrap();
    let new = std::fs::read_to_string(&file).unwrap();
    assert!(!new.contains("Videos") && !new.contains("Projects"));
    assert_eq!(new.matches("href=\"file:///\"").count(), 1);
    assert!(new.contains("recentlyused:/files"));
}

#[test]
fn not_a_places_file_is_left_alone() {
    assert_eq!(
        with_place("junk", "file:///", "Root", "folder-root", &[]),
        None
    );
}
