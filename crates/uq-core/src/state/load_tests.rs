//! A bad value in one domain of `state.toml` costs only that domain (or field): the theme,
//! pins, other workspace rules and every other domain load, and the file is not moved aside.

use super::*;

const BASE: &str = "theme = \"rosewood\"\npinned = [\"firefox.desktop\", \"foot.desktop\"]\n";
const APPEARANCE: &str = "[appearance]\ncursor_size = 32\n";
const RULES: &str = "[layouts]\n\"1\" = \"master\"\n\"3\" = \"scrolling\"\n";

fn load_with(extra: &str) -> (State, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("state.toml");
    std::fs::write(&p, format!("{BASE}{extra}{APPEARANCE}{RULES}")).unwrap();
    let s = State::load(&p);
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        ["state.toml"],
        "{extra}: the file is not moved aside"
    );
    (s, dir)
}

fn assert_kept(s: &State, extra: &str) {
    assert_eq!(s.theme, "rosewood", "{extra}");
    assert_eq!(
        s.settings.pinned,
        ["firefox.desktop", "foot.desktop"],
        "{extra}"
    );
    assert_eq!(s.settings.appearance.cursor_size, Some(32), "{extra}");
    assert_eq!(s.layouts.get("1"), Some(&Layout::Master), "{extra}");
    assert_eq!(s.layouts.get("3"), Some(&Layout::Scrolling), "{extra}");
}

#[test]
fn bad_look_values_keep_state() {
    for extra in [
        "[look]\ngaps_in = 300\ngaps_out = 7\n",
        "[look]\nblur = 1\ngaps_out = 7\n",
        "[look]\nrounding = 41\ngaps_out = 7\n",
    ] {
        let (s, _d) = load_with(extra);
        assert_kept(&s, extra);
        assert_eq!(s.settings.look.rounding, None, "{extra}");
        assert_eq!(s.settings.look.blur, None, "{extra}");
        assert_eq!(s.settings.look.gaps_in, None, "{extra}");
    }
    // Per-field leniency keeps the good neighbour of a wrong-typed value.
    let (s, _d) = load_with("[look]\nblur = 1\ngaps_out = 7\n");
    assert_eq!(s.settings.look.gaps_out, Some(7));
    let (s, _d) = load_with("look = 5\n");
    assert_kept(&s, "look = 5");
}

#[test]
fn bad_layout_options_keep_state() {
    for extra in [
        "[layout_options]\ndwindle = 3\ndefault = \"master\"\n",
        "[layout_options]\ndefault = \"master\"\n[layout_options.master]\nmfact = 0.95\n",
        "layout_options = 3\n",
    ] {
        let (s, _d) = load_with(extra);
        assert_kept(&s, extra);
        assert_eq!(s.settings.layout_options.master.mfact, None, "{extra}");
    }
    let (s, _d) = load_with("[layout_options]\ndwindle = 3\ndefault = \"master\"\n");
    assert_eq!(s.settings.layout_options.default, Some(Layout::Master));
}

#[test]
fn unknown_workspace_layout_drops_only_that_rule() {
    let (s, _d) = load_with("");
    assert_eq!(s.layouts.len(), 2);
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("state.toml");
    std::fs::write(
        &p,
        format!("{BASE}{APPEARANCE}[layouts]\n\"1\" = \"master\"\n\"2\" = \"spiral\"\n\"3\" = \"scrolling\"\n"),
    )
    .unwrap();
    let s = State::load(&p);
    assert_kept(&s, "spiral");
    assert_eq!(s.layouts.get("2"), None);
    assert!(p.exists());
}

#[test]
fn bad_shell_value_keeps_state() {
    let extra = "[shell]\nclock_24h = 3\nterminal = \"foot.desktop\"\n";
    let (s, _d) = load_with(extra);
    assert_kept(&s, extra);
    assert!(s.settings.shell.clock_24h);
    assert_eq!(s.settings.shell.terminal.as_deref(), Some("foot.desktop"));
}

#[test]
fn bad_domain_falls_back_alone() {
    // Each of these parses but breaks a rule; only its own domain resets.
    for extra in [
        "[idle]\ndim = 500\nlock = 300\n",
        "[mouse]\nscroll_factor = 50.0\n",
        "[wallpaper.outputs.\"*\"]\nimage = \"relative.png\"\n",
    ] {
        let (s, _d) = load_with(extra);
        assert_kept(&s, extra);
    }
    let (s, _d) =
        load_with("[mouse]\nscroll_factor = 50.0\nleft_handed = true\n[idle]\nlock = 250\n");
    let mouse = crate::settings::MouseSettings::default();
    assert_eq!(s.settings.mouse.scroll_factor, mouse.scroll_factor);
    assert!(
        s.settings.mouse.left_handed,
        "the good key beside it is kept"
    );
    assert_eq!(
        s.settings.idle.lock,
        Some(250),
        "a valid idle table is kept"
    );
}

#[test]
fn wrong_typed_phase2_values_keep_state() {
    for extra in [
        "[idle]\ndim = \"soon\"\n",
        "[notif]\nbackend = 4\n",
        "[privacy]\nrecord_launches = \"no\"\n",
        "weather_location = 3\n",
        "night = 5\n",
    ] {
        let (s, _d) = load_with(extra);
        assert_kept(&s, extra);
    }
    // A wrong-typed key costs only itself; its neighbours in the table load.
    let (s, _d) = load_with(
        "[night]\nenabled = true\ntemperature = \"warm\"\n\
         [privacy]\nrecord_launches = \"no\"\npublic_ip_lookup = true\n\
         [idle]\ndim = \"soon\"\nlock = 250\n",
    );
    let d = crate::settings::Settings::default();
    assert!(s.settings.night.enabled);
    assert_eq!(s.settings.night.temperature, d.night.temperature);
    assert!(s.settings.privacy.public_ip_lookup);
    assert_eq!(
        s.settings.privacy.record_launches,
        d.privacy.record_launches
    );
    assert_eq!(
        (s.settings.idle.dim, s.settings.idle.lock),
        (d.idle.dim, Some(250))
    );
}

#[test]
fn bad_pin_entries_are_dropped_not_all_pins() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("state.toml");
    std::fs::write(
        &p,
        "pinned = [\"firefox.desktop\", \"bad id\", 4, \"foot.desktop\", \"firefox.desktop\"]\n",
    )
    .unwrap();
    let s = State::load(&p);
    assert_eq!(s.settings.pinned, ["firefox.desktop", "foot.desktop"]);
    assert!(p.exists());
}

#[test]
fn stored_rules_over_the_limits_are_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("state.toml");
    let mut src = String::from("theme = \"rosewood\"\n[layouts]\n");
    src.push_str("web = \"master\"\n\"name:web\" = \"scrolling\"\n");
    src.push_str(&format!("\"{}\" = \"master\"\n", "a".repeat(65)));
    src.push_str("\"a\\u0001b\" = \"master\"\n");
    for i in 1..=63 {
        src.push_str(&format!("\"{i}\" = \"dwindle\"\n"));
    }
    std::fs::write(&p, &src).unwrap();
    let mut s = State::load(&p);
    assert_eq!(s.theme, "rosewood");
    assert!(p.exists());
    assert_eq!(s.layouts.len(), 64, "63 numbered rules and name:web");
    assert_eq!(s.layouts.get("name:web"), Some(&Layout::Scrolling));
    assert!(!s.layouts.contains_key("web"), "keys are normalised");
    assert!(s.layouts.keys().all(|k| k.chars().count() <= 64));
    assert!(!s.layouts.keys().any(|k| k.contains('\u{1}')));
    // The section stays writable: what GetSection returns, SetSection accepts.
    let v = s.section("layouts").unwrap();
    s.set_section("layouts", v).unwrap();

    for i in 64..=70 {
        src.push_str(&format!("\"{i}\" = \"dwindle\"\n"));
    }
    std::fs::write(&p, &src).unwrap();
    let mut s = State::load(&p);
    assert_eq!(s.layouts.len(), 64, "at most 64 rules are kept");
    let v = s.section("layouts").unwrap();
    s.set_section("layouts", v).unwrap();
}

/// The lock screen reads these from the file itself (`fromState` in shell/logic/shellprefs.js),
/// so each has to be written as `key = value` straight under `[group]`.
#[test]
fn the_lock_screens_settings_are_where_it_looks() {
    let mut s = State::default();
    s.settings.shell.clock_24h = false;
    s.settings.lockscreen.media = true;
    let text = s.to_toml().unwrap();
    let under = |group: &str| {
        text.split(&format!("\n[{group}]\n"))
            .nth(1)
            .and_then(|t| t.split("\n[").next())
            .unwrap_or_default()
            .to_string()
    };
    assert!(under("shell").contains("clock_24h = false"), "{text}");
    assert!(under("lockscreen").contains("media = true"), "{text}");
}
