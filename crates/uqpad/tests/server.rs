//! The daemon's state with a recording keyboard and compositor: pause reasons, requests, and
//! what reaches the shell.

use uqpad::config::{Config, Confirm};
use uqpad::focus::{self, Window};
use uqpad::hypr::Compositor;
use uqpad::ipc::{KeyState, Request};
use uqpad::map::action::lua;
use uqpad::map::{Mouse, PAUSE_HOLD_MS};
use uqpad::pad::{Button, PadEvent};
use uqpad::server::Core;
use uqpad::wl::Sink;

#[derive(Default)]
struct Rec(Vec<String>);

impl Sink for Rec {
    fn key(&mut self, key: &str, mods: u8, down: bool) {
        self.0.push(format!(
            "key {key} {mods} {}",
            if down { "down" } else { "up" }
        ));
    }
    fn text(&mut self, text: &str) {
        self.0.push(format!("text {text}"));
    }
    fn click(&mut self, button: Mouse, down: bool) {
        self.0.push(format!("click {button:?} {down}"));
    }
    fn motion(&mut self, dx: f64, dy: f64) {
        self.0.push(format!("motion {dx} {dy}"));
    }
    fn motion_to(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.0.push(format!("to {x} {y} {w} {h}"));
    }
    fn scroll(&mut self, dx: f64, dy: f64) {
        self.0.push(format!("scroll {dx} {dy}"));
    }
    fn wheel(&mut self, notches: i32) {
        self.0.push(format!("wheel {notches}"));
    }
    fn release_all(&mut self) {
        self.0.push("release_all".into());
    }
}

#[derive(Default)]
struct Lua(Vec<String>);

impl Compositor for Lua {
    fn eval(&mut self, lua: &str) {
        self.0.push(lua.to_string());
    }
}

/// What reached the shell, less the "a pad is in use" lines.
fn shell(c: &Core<Rec, Lua>) -> Vec<&str> {
    c.outbox
        .iter()
        .map(String::as_str)
        .filter(|l| !l.contains("\"activity\""))
        .collect()
}

fn core(config: Config) -> Core<Rec, Lua> {
    let mut c = Core::new(Rec::default(), Lua::default(), config);
    c.outbox.clear();
    c
}

fn tap(c: &mut Core<Rec, Lua>, b: Button, now: u64) {
    c.pad(PadEvent::Button(b, true), now);
    c.pad(PadEvent::Button(b, false), now + 20);
}

fn game() -> Window {
    Window {
        class: "steam_app_1245620".into(),
        title: "ELDEN RING".into(),
        pid: 4242,
    }
}

fn editor() -> Window {
    Window {
        class: "org.kde.kwrite".into(),
        title: "notes".into(),
        pid: 77,
    }
}

#[test]
fn buttons_reach_the_keyboard_the_compositor_and_the_shell() {
    let mut c = core(Config::default());
    tap(&mut c, Button::South, 0);
    assert_eq!(c.sink.0, ["key Return 0 down", "key Return 0 up"]);
    c.pad(PadEvent::Button(Button::Select, true), 100);
    tap(&mut c, Button::East, 110);
    c.pad(PadEvent::Button(Button::Select, false), 150);
    assert_eq!(c.compositor.0, [lua::CLOSE]);
    tap(&mut c, Button::Start, 180);
    tap(&mut c, Button::West, 200);
    assert_eq!(
        shell(&c),
        [
            r#"{"dir":"appmenu","do":"toggle","ev":"shell"}"#,
            r#"{"do":"toggle","ev":"osk"}"#
        ]
    );
}

#[test]
fn a_game_taking_focus_pauses_and_leaving_it_resumes() {
    let mut c = core(Config::default());
    c.pad(PadEvent::Button(Button::R2, true), 0);
    c.focus(Some(game()), false);
    assert!(c.mapper.paused());
    assert!(
        c.sink.0.contains(&"click Left false".to_string()),
        "the held click was let go: {:?}",
        c.sink.0
    );
    let state: serde_json::Value = serde_json::from_str(c.outbox.last().unwrap()).unwrap();
    assert_eq!(state["paused"], true);
    assert_eq!(state["why"], "game");
    assert_eq!(state["game"], "steam_app_1245620");
    c.sink.0.clear();
    tap(&mut c, Button::South, 100);
    assert!(c.sink.0.is_empty(), "the game has the pad");
    c.focus(Some(editor()), false);
    assert!(!c.mapper.paused());
    tap(&mut c, Button::South, 200);
    assert_eq!(c.sink.0, ["key Return 0 down", "key Return 0 up"]);
}

#[test]
fn the_keyboard_open_over_a_game_takes_the_controller_until_it_closes() {
    let mut c = core(Config::default());
    // romforge's fullscreen mode reads the pad itself, so it counts as a game.
    c.focus(Some(game()), true);
    assert!(c.mapper.paused());
    assert_eq!(c.status()["osk_in_games"], true);
    let reply = c.request(Request::Osk { open: true });
    assert_eq!(
        (reply["paused"].clone(), reply["osk"].clone()),
        (false.into(), true.into())
    );
    c.outbox.clear();
    c.sink.0.clear();
    tap(&mut c, Button::Right, 0);
    tap(&mut c, Button::West, 100);
    assert_eq!(shell(&c), [r#"{"dir":"right","do":"nav","ev":"osk"}"#]);
    assert_eq!(c.sink.0, ["key BackSpace 0 down", "key BackSpace 0 up"]);
    // Closed: the game has the controller again.
    let reply = c.request(Request::Osk { open: false });
    assert_eq!(
        (reply["paused"].clone(), reply["why"].clone()),
        (true.into(), "game".into())
    );
    c.sink.0.clear();
    tap(&mut c, Button::South, 200);
    assert!(
        c.sink.0.iter().all(|l| l == "release_all"),
        "{:?}",
        c.sink.0
    );
}

#[test]
fn the_chord_switches_control_on_inside_a_game_until_focus_moves() {
    let mut c = core(Config::default());
    c.focus(Some(game()), false);
    c.pad(PadEvent::Button(Button::L3, true), 0);
    c.pad(PadEvent::Button(Button::R3, true), 0);
    c.tick(PAUSE_HOLD_MS, 8);
    assert!(!c.mapper.paused(), "on, by the owner's choice");
    // The same game looked at again (the periodic check) keeps the choice.
    c.focus(Some(game()), true);
    assert!(!c.mapper.paused());
    c.focus(Some(editor()), false);
    c.focus(Some(game()), false);
    assert!(c.mapper.paused(), "back in the game it stands back again");
}

#[test]
fn the_chord_on_the_desktop_pauses_until_it_is_pressed_again() {
    let mut c = core(Config::default());
    c.pad(PadEvent::Button(Button::L3, true), 0);
    c.pad(PadEvent::Button(Button::R3, true), 0);
    c.tick(PAUSE_HOLD_MS, 8);
    assert!(c.mapper.paused());
    assert_eq!(c.status()["why"], "you");
    c.focus(Some(editor()), false);
    assert!(c.mapper.paused(), "a pause by hand outlives focus changes");
    for b in [Button::L3, Button::R3] {
        c.pad(PadEvent::Button(b, false), 900);
    }
    for b in [Button::L3, Button::R3] {
        c.pad(PadEvent::Button(b, true), 1000);
    }
    c.tick(1000 + PAUSE_HOLD_MS, 8);
    assert!(!c.mapper.paused());
}

#[test]
fn switched_off_in_settings_it_stays_off_but_still_types() {
    let mut c = core(Config {
        enabled: false,
        ..Config::default()
    });
    assert!(c.mapper.paused());
    assert_eq!(c.status()["why"], "off");
    tap(&mut c, Button::South, 0);
    assert!(
        c.sink.0.iter().all(|l| l == "release_all"),
        "{:?}",
        c.sink.0
    );
    c.sink.0.clear();
    let reply = c.request(Request::Key {
        key: "a".into(),
        mods: vec!["shift".into()],
        state: None,
    });
    assert_eq!(reply["ok"], true);
    assert_eq!(c.sink.0, ["key a 1 down", "key a 1 up"]);
    c.set_config(Config::default());
    assert!(!c.mapper.paused());
}

#[test]
fn requests_from_the_shell() {
    let mut c = core(Config::default());
    c.request(Request::Key {
        key: "BackSpace".into(),
        mods: vec![],
        state: Some(KeyState::Down),
    });
    c.request(Request::Key {
        key: "BackSpace".into(),
        mods: vec![],
        state: Some(KeyState::Up),
    });
    c.request(Request::Text {
        text: "héllo".into(),
    });
    c.request(Request::Pointer {
        x: 10,
        y: 20,
        w: 1280,
        h: 720,
    });
    assert_eq!(
        c.sink.0,
        [
            "key BackSpace 0 down",
            "key BackSpace 0 up",
            "text héllo",
            "to 10 20 1280 720"
        ]
    );
    // The keyboard opening changes what the d-pad does.
    assert_eq!(c.request(Request::Osk { open: true })["osk"], true);
    c.outbox.clear();
    tap(&mut c, Button::Right, 0);
    assert_eq!(shell(&c), [r#"{"dir":"right","do":"nav","ev":"osk"}"#]);
    let reply = c.request(Request::Pause { paused: true });
    assert_eq!(
        (reply["paused"].clone(), reply["why"].clone()),
        (true.into(), "you".into())
    );
    assert_eq!(c.request(Request::Pause { paused: false })["paused"], false);
}

#[test]
fn a_nintendo_pad_swaps_confirm_unless_settings_say_otherwise() {
    let mut c = core(Config::default());
    c.set_pads(vec!["Nintendo Switch Pro Controller".into()], true);
    tap(&mut c, Button::East, 0);
    assert_eq!(c.sink.0, ["key Return 0 down", "key Return 0 up"]);
    c.set_config(Config {
        confirm: Confirm::South,
        ..Config::default()
    });
    c.sink.0.clear();
    tap(&mut c, Button::East, 100);
    assert_eq!(c.sink.0, ["key Escape 0 down", "key Escape 0 up"]);
}

#[test]
fn what_counts_as_a_game() {
    let cfg = Config {
        games: vec!["MyGame".into()],
        not_games: vec!["retroarch".into()],
        ..Config::default()
    };
    let w = |class: &str, title: &str| Window {
        class: class.into(),
        title: title.into(),
        pid: 1,
    };
    assert!(focus::is_game(&w("steam_app_620", "Portal 2"), &cfg, false));
    assert!(focus::is_game(&w("gamescope", ""), &cfg, false));
    assert!(focus::is_game(&w("eldenring.exe", ""), &cfg, false));
    assert!(
        focus::is_game(&w("mygame", ""), &cfg, false),
        "the owner's list, any case"
    );
    assert!(
        !focus::is_game(&w("RetroArch", ""), &cfg, true),
        "the owner's exceptions win"
    );
    assert!(focus::is_game(
        &w("steam", "Steam Big Picture Mode"),
        &cfg,
        true
    ));
    assert!(
        !focus::is_game(&w("steam", "Steam"), &cfg, true),
        "Steam holds every pad open"
    );
    assert!(!focus::is_game(&w("firefox", ""), &cfg, false));
    assert!(
        focus::is_game(&w("firefox", "Cloud gaming"), &cfg, true),
        "it opened the controller"
    );
}

#[test]
fn a_window_whose_program_has_a_controller_open_is_found_through_proc() {
    // A made-up /proc: 100 is the window, 101 its child with the pad open, 200 someone else.
    let proc_dir = tempfile::tempdir().unwrap();
    let mk = |pid: i32, ppid: i32, link: Option<&str>| {
        let d = proc_dir.path().join(pid.to_string());
        std::fs::create_dir_all(d.join("fd")).unwrap();
        std::fs::write(
            d.join("stat"),
            format!("{pid} (my (odd) name) S {ppid} 1 1 0"),
        )
        .unwrap();
        if let Some(to) = link {
            std::os::unix::fs::symlink(to, d.join("fd/7")).unwrap();
        }
    };
    mk(100, 1, None);
    mk(101, 100, Some("/dev/input/event21"));
    mk(200, 1, Some("/dev/input/js0"));
    mk(300, 1, Some("/dev/null"));
    assert!(focus::holds_pad(proc_dir.path(), 100, 999));
    assert!(focus::holds_pad(proc_dir.path(), 200, 999));
    assert!(!focus::holds_pad(proc_dir.path(), 300, 999));
    assert!(
        !focus::holds_pad(proc_dir.path(), 200, 200),
        "uqpad itself never counts"
    );
    assert!(!focus::holds_pad(proc_dir.path(), 0, 999));
}

#[test]
fn pad_use_reaches_the_shell_at_most_every_twenty_seconds_even_in_a_game() {
    use uqpad::pad::Stick;
    use uqpad::server::ACTIVITY_EVERY_MS;
    let mut c = core(Config::default());
    let activity = |c: &Core<Rec, Lua>| {
        c.outbox
            .iter()
            .filter(|l| l.contains("\"activity\""))
            .count()
    };
    // A stick resting just off centre (drift) is not use.
    c.pad(PadEvent::Stick(Stick::Left, 0.2, 0.1), 0);
    assert_eq!(activity(&c), 0);
    c.pad(PadEvent::Button(Button::South, true), 10);
    c.pad(PadEvent::Button(Button::South, false), 40);
    c.pad(PadEvent::Button(Button::South, true), 5_000);
    assert_eq!(activity(&c), 1);
    c.focus(
        Some(Window {
            class: "steam_app_1".into(),
            ..Window::default()
        }),
        false,
    );
    c.pad(
        PadEvent::Stick(Stick::Right, 0.9, 0.0),
        10 + ACTIVITY_EVERY_MS,
    );
    assert_eq!(activity(&c), 2);
}

#[test]
fn the_shell_can_click_and_start_arranging_the_window() {
    let mut c = core(Config::default());
    let r: Request = serde_json::from_str(r#"{"cmd":"click","button":"right"}"#).unwrap();
    assert_eq!(c.request(r)["ok"], true);
    c.request(serde_json::from_str(r#"{"cmd":"click"}"#).unwrap());
    assert_eq!(
        c.sink.0,
        [
            "click Right true",
            "click Right false",
            "click Left true",
            "click Left false"
        ]
    );
    c.request(serde_json::from_str(r#"{"cmd":"arrange"}"#).unwrap());
    assert_eq!(c.compositor.0, [uqpad::server::ARRANGE]);
}
