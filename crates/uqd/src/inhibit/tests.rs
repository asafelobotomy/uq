use super::*;

fn holds() -> (IdleHolds, broadcast::Receiver<Event>) {
    let (tx, rx) = broadcast::channel(8);
    (IdleHolds::new(tx), rx)
}

fn next(rx: &mut broadcast::Receiver<Event>) -> Option<Vec<String>> {
    match rx.try_recv() {
        Ok(Event::IdleInhibitorsChanged(apps)) => Some(apps),
        _ => None,
    }
}

#[test]
fn an_app_is_listed_once_for_as_long_as_it_holds() {
    let (h, mut rx) = holds();
    h.hold("/r/1", "org.videolan.VLC");
    h.hold("/r/2", "org.videolan.VLC");
    h.hold("/r/3", "");
    assert_eq!(h.apps(), ["", "org.videolan.VLC"]);
    assert_eq!(next(&mut rx).unwrap(), ["org.videolan.VLC"]);
    next(&mut rx);
    assert_eq!(next(&mut rx).unwrap(), ["", "org.videolan.VLC"]);
    h.release("/r/1");
    assert_eq!(h.apps(), ["", "org.videolan.VLC"]);
    h.release("/r/2");
    h.release("/r/3");
    assert!(h.apps().is_empty());
    next(&mut rx);
    next(&mut rx);
    assert_eq!(next(&mut rx).unwrap(), Vec::<String>::new());
}

#[test]
fn releasing_an_unknown_handle_says_nothing() {
    let (h, mut rx) = holds();
    h.release("/r/9");
    assert!(next(&mut rx).is_none());
}

#[test]
fn clones_share_the_list() {
    let (h, _rx) = holds();
    h.clone().hold("/r/1", "org.example.Call");
    assert_eq!(h.apps(), ["org.example.Call"]);
}

#[test]
fn the_state_has_the_lock_and_a_running_session() {
    let s = state(true);
    assert!(bool::try_from(&*s["screensaver-active"]).unwrap());
    assert_eq!(u32::try_from(&*s["session-state"]).unwrap(), 1);
    assert!(!bool::try_from(&*state(false)["screensaver-active"]).unwrap());
}
