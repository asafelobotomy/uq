//! Startup-page switches for files of the user's own: off sets the file aside, on brings it
//! back, and an app's own switch (which writes or removes the file) wins when it is newer.

use super::*;
use uq_core::autostart::scan::{Source, resolve};

const APP: &str = "io.github.asafelobotomy.uqbit.desktop";
const ENTRY: &str = "[Desktop Entry]\nType=Application\nName=uQbit\nExec=uqbit --hidden\n";

fn on(id: &str) -> Autostart {
    let mut a = off(id);
    a.files[0].enabled = Some(true);
    a
}

fn aside_path(d: &Dirs, id: &str) -> PathBuf {
    d.p.autostart_off().join(id)
}

/// The Startup page's row for `id`: (enabled, source).
fn row(d: &Dirs, state: &Autostart, id: &str) -> (bool, Source) {
    let rows = resolve(
        &found_with_aside(&d.p),
        state,
        &Compat::default(),
        &|_| None,
        &|_| true,
    );
    let r = rows.into_iter().find(|r| r.id == id).expect("row");
    (r.enabled, r.source)
}

#[test]
fn off_sets_the_file_aside_and_on_brings_it_back() {
    let d = dirs();
    put(&user_entry(&d, APP), ENTRY);
    let mut state = off(APP);
    assert_eq!(apply_own_switches(&d.p, &mut state), (true, None));
    // The app's own switch looks at the file: it now says off too.
    assert!(!present(&user_entry(&d, APP)));
    assert_eq!(read(&aside_path(&d, APP)), ENTRY);
    assert!(state.files.is_empty(), "the file carries the choice now");
    assert_eq!(row(&d, &state, APP), (false, Source::Yours));

    let mut state = on(APP);
    assert_eq!(apply_own_switches(&d.p, &mut state), (true, None));
    assert_eq!(read(&user_entry(&d, APP)), ENTRY);
    assert!(!present(&aside_path(&d, APP)));
    assert!(state.files.is_empty());
    assert_eq!(row(&d, &state, APP), (true, Source::Yours));
}

#[test]
fn the_apps_newer_switch_wins() {
    let d = dirs();
    put(&user_entry(&d, APP), ENTRY);
    let mut state = off(APP);
    apply_own_switches(&d.p, &mut state);
    // The app's own switch turns it on again: it writes its file.
    put(&user_entry(&d, APP), ENTRY);
    assert_eq!(row(&d, &state, APP), (true, Source::Yours));
    // The next sync drops uQ's old copy and changes nothing else.
    assert_eq!(apply_own_switches(&d.p, &mut state), (false, None));
    assert!(!present(&aside_path(&d, APP)));
    assert_eq!(read(&user_entry(&d, APP)), ENTRY);
    // And the app turning it off (removing the file) leaves no row behind.
    std::fs::remove_file(user_entry(&d, APP)).unwrap();
    let rows = resolve(
        &found_with_aside(&d.p),
        &state,
        &Compat::default(),
        &|_| None,
        &|_| true,
    );
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn an_old_off_choice_is_carried_over() {
    // A state from before uQ moved such files: the choice overrides the file until the sync
    // moves it, and the row says off throughout.
    let d = dirs();
    put(&user_entry(&d, APP), ENTRY);
    let mut state = off(APP);
    assert_eq!(row(&d, &state, APP), (false, Source::Yours));
    apply_own_switches(&d.p, &mut state);
    assert_eq!(row(&d, &state, APP), (false, Source::Yours));
}

#[test]
fn a_failed_move_keeps_the_choice() {
    let d = dirs();
    put(&user_entry(&d, APP), ENTRY);
    // Something that isn't a folder where the set-aside folder goes.
    put(&d.p.autostart_off(), "not a folder");
    let mut state = off(APP);
    let (changed, failed) = apply_own_switches(&d.p, &mut state);
    assert!(!changed);
    assert!(failed.is_some_and(|m| m.contains(APP)));
    assert_eq!(state, off(APP));
    assert_eq!(row(&d, &state, APP), (false, Source::Yours));
}

#[test]
fn on_never_replaces_a_file_already_there() {
    let d = dirs();
    put(&aside_path(&d, APP), ENTRY);
    put(&user_entry(&d, APP), MINE);
    let mut state = on(APP);
    apply_own_switches(&d.p, &mut state);
    assert_eq!(read(&user_entry(&d, APP)), MINE);
}

#[test]
fn system_entries_still_use_hidden_copies() {
    let d = dirs();
    let id = "nm-applet.desktop";
    system_entry(&d, id, APPLET);
    let mut state = off(id);
    assert_eq!(apply_own_switches(&d.p, &mut state), (false, None));
    assert_eq!(state, off(id));
    assert!(!present(&aside_path(&d, id)));
    // A file of the user's own that shadows a system entry keeps its choice as well.
    put(&user_entry(&d, id), MINE);
    assert_eq!(apply_own_switches(&d.p, &mut state), (false, None));
    assert_eq!(read(&user_entry(&d, id)), MINE);
}
