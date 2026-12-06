use super::*;

fn guard(locked: Option<bool>, sleep_pending: bool) -> Guard {
    Guard {
        locked,
        sleep_pending,
    }
}

#[test]
fn sleep_while_unlocked_starts_the_lock_and_waits() {
    let mut g = guard(Some(false), false);
    assert_eq!(g.step(Event::Sleep(true)), vec![Action::StartLock]);
    assert!(g.sleep_pending);
    // Hyprland reports the lock: the sleep may go ahead once it has drawn.
    assert_eq!(
        g.step(Event::Locked(Some(true))),
        vec![Action::SleepReadySoon]
    );
    assert_eq!(g.step(Event::Sleep(false)), vec![]);
    assert!(!g.sleep_pending);
}

#[test]
fn sleep_while_locked_goes_ahead() {
    let mut g = guard(Some(true), false);
    assert_eq!(g.step(Event::Sleep(true)), vec![Action::SleepReadySoon]);
}

#[test]
fn sleep_with_no_compositor_known_still_locks() {
    let mut g = guard(None, false);
    assert_eq!(g.step(Event::Sleep(true)), vec![Action::StartLock]);
}

#[test]
fn lock_request_only_when_not_locked() {
    assert_eq!(
        guard(Some(false), false).step(Event::LockRequested),
        vec![Action::StartLock]
    );
    assert_eq!(
        guard(None, false).step(Event::LockRequested),
        vec![Action::StartLock]
    );
    assert_eq!(guard(Some(true), false).step(Event::LockRequested), vec![]);
}

#[test]
fn locked_without_a_lock_screen_starts_one() {
    // Hyprland came back locked after a crash (start-hyprland --locked) and nothing runs uq-lock.
    let mut g = guard(None, false);
    assert_eq!(g.step(Event::Locked(Some(true))), vec![]);
    assert_eq!(
        g.step(Event::Check { unit_active: false }),
        vec![Action::StartLock]
    );
    assert_eq!(g.step(Event::Check { unit_active: true }), vec![]);
}

#[test]
fn checks_do_nothing_unless_locked() {
    for locked in [None, Some(false)] {
        assert_eq!(
            guard(locked, false).step(Event::Check { unit_active: false }),
            vec![]
        );
    }
}

#[test]
fn unlock_and_compositor_loss_are_only_recorded() {
    let mut g = guard(Some(true), true);
    assert_eq!(g.step(Event::Locked(Some(false))), vec![]);
    assert_eq!(g.locked, Some(false));
    assert_eq!(g.step(Event::Locked(None)), vec![]);
    assert_eq!(g.locked, None);
}

#[test]
fn reconnect_backs_off_to_the_cap() {
    assert_eq!(reconnect_delay(0), Duration::from_secs(1));
    assert_eq!(reconnect_delay(1), Duration::from_secs(2));
    assert_eq!(reconnect_delay(3), Duration::from_secs(8));
    assert_eq!(reconnect_delay(4), MAX_RECONNECT);
    assert_eq!(reconnect_delay(99), MAX_RECONNECT);
}

#[test]
fn display_from_the_user_manager() {
    let dump = "HOME=/home/a\nWAYLAND_DISPLAY=wayland-1\nXDG_RUNTIME_DIR=/run/user/1000\n";
    assert_eq!(display_from_env_dump(dump), Some("wayland-1".into()));
    assert_eq!(display_from_env_dump("WAYLAND_DISPLAY=\n"), None);
    assert_eq!(display_from_env_dump("HOME=/x\n"), None);
    assert_eq!(
        display_from_env_dump("WAYLAND_DISPLAY='wayland-2'\n"),
        Some("wayland-2".into())
    );
}
