//! Tests for the look, layout-option and animation parts of `generated.lua`.

use super::super::{StartupRender, emit_generated};
use crate::settings::{ForceSplit, Look, NewStatus, Orientation, Settings};
use crate::theme::{Theme, Variant, tests::FIXTURE};
use std::collections::BTreeMap;

fn render(s: &Settings) -> String {
    let t = Theme::from_toml(FIXTURE, "fixture", Variant::Dark).unwrap();
    let out = emit_generated(
        &t,
        &BTreeMap::new(),
        &crate::rules::Rules::default(),
        &crate::keybinds::Keybinds::default(),
        s,
        &StartupRender::default(),
    );
    // These tests are about look and layout options, not the shortcuts block.
    out.split("\n-- Keyboard shortcuts")
        .next()
        .unwrap()
        .to_string()
}

/// The default animation block, byte for byte.
const OLD: &str = r##"hl.curve("easeOutQuint", { type = "bezier", points = { {0.23, 1},  {0.32, 1} } })
hl.curve("linear",       { type = "bezier", points = { {0, 0},     {1, 1}    } })
hl.curve("almostLinear", { type = "bezier", points = { {0.5, 0.5}, {0.75, 1} } })
hl.curve("quick",        { type = "bezier", points = { {0.15, 0},  {0.1, 1}  } })

hl.animation({ leaf = "global",           enabled = true, speed = 10,   bezier = "default" })
hl.animation({ leaf = "border",           enabled = true, speed = 5.39, bezier = "easeOutQuint" })
hl.animation({ leaf = "windows",          enabled = true, speed = 4.79, bezier = "easeOutQuint" })
hl.animation({ leaf = "windowsIn",        enabled = true, speed = 4.1,  bezier = "easeOutQuint", style = "popin 87%" })
hl.animation({ leaf = "windowsOut",       enabled = true, speed = 1.49, bezier = "linear",       style = "popin 87%" })
hl.animation({ leaf = "fade",             enabled = true, speed = 3.03, bezier = "quick" })
hl.animation({ leaf = "layers",           enabled = true, speed = 3.81, bezier = "easeOutQuint" })
hl.animation({ leaf = "workspaces",       enabled = true, speed = 1.94, bezier = "almostLinear", style = "slide" })
hl.animation({ leaf = "specialWorkspace", enabled = true, speed = 1.94, bezier = "almostLinear", style = "slidefadevert 20%" })
"##;

#[test]
fn animation_leaves_match_old_base_lua() {
    let out = render(&Settings::default());
    let mut at = 0;
    for line in OLD.lines().filter(|l| !l.is_empty()) {
        let i = out[at..].find(&format!("{line}\n")).unwrap_or_else(|| {
            panic!("missing or out of order: {line}\n{out}");
        });
        at += i + line.len();
    }
    assert!(out.contains(OLD), "block differs\n{out}");
    assert!(
        !out.contains("animations ="),
        "nothing unset is emitted\n{out}"
    );
}

#[test]
fn unset_look_uses_theme_tokens() {
    let out = render(&Settings::default());
    for want in [
        "gaps_in = 5,",
        "gaps_out = 12,",
        "border_size = 2,",
        "rounding = 10,",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
    // Shadow colour is always themed; enabled/blur stay off until look sets them.
    assert!(
        out.contains(r#"shadow = { color = "rgba(1a1a1aee)" },"#),
        "{out}"
    );
    for no in ["blur", "layout =", "dwindle", "master", "scrolling"] {
        assert!(!out.contains(no), "{no}\n{out}");
    }
    let s = Settings {
        look: Look {
            gaps_in: Some(0),
            gaps_out: Some(30),
            border_width: Some(4),
            rounding: Some(0),
            ..Look::default()
        },
        ..Settings::default()
    };
    let out = render(&s);
    for want in [
        "gaps_in = 0,",
        "gaps_out = 30,",
        "border_size = 4,",
        "rounding = 0,",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
}

#[test]
fn blur_table_only_with_set_keys() {
    let mut s = Settings::default();
    s.look.blur_passes = Some(3);
    let out = render(&s);
    assert!(out.contains("blur = { passes = 3 },"), "{out}");
    s.look.blur = Some(false);
    s.look.blur_size = Some(8);
    s.look.shadow = Some(true);
    s.look.animations = Some(false);
    let out = render(&s);
    assert!(
        out.contains("blur = { enabled = false, size = 8, passes = 3 },"),
        "{out}"
    );
    assert!(
        out.contains(r#"shadow = { enabled = true, color = "rgba(1a1a1aee)" },"#),
        "{out}"
    );
    assert!(out.contains("animations = { enabled = false },"), "{out}");
}

#[test]
fn reduce_motion_turns_animations_off() {
    let mut s = Settings::default();
    assert!(!render(&s).contains("animations = {"));
    s.ui.reduce_motion = true;
    let out = render(&s);
    assert!(out.contains("animations = { enabled = false },"), "{out}");
    // Even when the look turns them on.
    s.look.animations = Some(true);
    let out = render(&s);
    assert!(out.contains("animations = { enabled = false },"), "{out}");
    assert!(!out.contains("animations = { enabled = true },"), "{out}");
}

#[test]
fn speed_scales_leaves() {
    let mut s = Settings::default();
    s.look.animation_speed = Some(2.0);
    let out = render(&s);
    assert!(
        out.contains("leaf = \"windowsIn\",        enabled = true, speed = 2.05,"),
        "{out}"
    );
    assert!(out.contains("speed = 5,    bezier = \"default\""), "{out}");
    s.look.animation_speed = Some(4.0);
    let out = render(&s);
    assert!(out.contains("speed = 0.37,"), "{out}");
    s.look.animation_speed = Some(0.25);
    let out = render(&s);
    assert!(out.contains("speed = 40,"), "{out}");
}

#[test]
fn layout_options_emit_only_set_keys() {
    let mut s = Settings::default();
    s.layout_options.dwindle.force_split = Some(ForceSplit::Right);
    s.layout_options.master.new_status = Some(NewStatus::Master);
    let out = render(&s);
    assert!(out.contains("dwindle = { force_split = 2 },"), "{out}");
    assert!(
        out.contains("master = { new_status = \"master\" },"),
        "{out}"
    );
    assert!(!out.contains("scrolling"), "{out}");
    assert!(!out.contains("preserve_split"), "{out}");
    s.layout_options.master.orientation = Some(Orientation::Top);
    s.layout_options.master.mfact = Some(0.6);
    s.layout_options.default = Some(crate::lua::Layout::Scrolling);
    s.layout_options.scrolling.column_width = Some(0.5);
    s.layout_options.scrolling.fullscreen_on_one_column = Some(true);
    let out = render(&s);
    assert!(out.contains("layout = \"scrolling\","), "{out}");
    assert!(
        out.contains("master = { mfact = 0.6, new_status = \"master\", orientation = \"top\" },"),
        "{out}"
    );
    assert!(
        out.contains("scrolling = { column_width = 0.5, fullscreen_on_one_column = true },"),
        "{out}"
    );
}

#[test]
fn animation_styles_and_spring() {
    use crate::settings::{WindowAnimation, WorkspaceAnimation};
    let mut s = Settings::default();
    s.look.window_animation = Some(WindowAnimation::Slide);
    s.look.workspace_animation = Some(WorkspaceAnimation::Slidefade);
    let out = render(&s);
    for want in [
        "leaf = \"windowsIn\",        enabled = true, speed = 4.1,  bezier = \"easeOutQuint\", style = \"slide\" })",
        "leaf = \"windowsOut\",       enabled = true, speed = 1.49, bezier = \"linear\",       style = \"slide\" })",
        "leaf = \"workspaces\",       enabled = true, speed = 1.94, bezier = \"almostLinear\", style = \"slidefade 20%\" })",
        // The special workspace keeps its own style.
        "style = \"slidefadevert 20%\" })",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
    assert!(!out.contains("spring"), "{out}");
    s.look.bounce = Some(true);
    let out = render(&s);
    for want in [
        "hl.curve(\"uqSpring\", { type = \"spring\", mass = 1, stiffness = 238.12, damping = 24.21 })",
        "leaf = \"windows\",          enabled = true, speed = 4.79, spring = \"uqSpring\" })",
        "leaf = \"windowsIn\",        enabled = true, speed = 4.1,  spring = \"uqSpring\",",
        "leaf = \"windowsOut\",       enabled = true, speed = 1.49, bezier = \"linear\",",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
}

#[test]
fn dim_and_wobble_only_when_set() {
    let mut s = Settings::default();
    let out = render(&s);
    assert!(!out.contains("dim_") && !out.contains("wobble"), "{out}");
    s.look.dim_inactive = Some(true);
    s.look.dim_strength = Some(0.2);
    s.look.wobble = Some(false);
    let out = render(&s);
    assert!(out.contains("        dim_inactive = true,\n"), "{out}");
    assert!(out.contains("        dim_strength = 0.2,\n"), "{out}");
    assert!(!out.contains("wobble"), "off is left out\n{out}");
    s.look.wobble = Some(true);
    assert!(render(&s).contains("        wobble = { enabled = true },\n"));
}

#[test]
fn layouts_render_hyprlands_names() {
    let mut s = Settings::default();
    s.layout_options.default = Some(crate::lua::Layout::Grid);
    assert!(render(&s).contains("layout = \"lua:grid\","));
    s.layout_options.default = Some(crate::lua::Layout::Monocle);
    assert!(render(&s).contains("layout = \"monocle\","));
    assert_eq!(
        crate::lua::emit_workspace_rule("3", crate::lua::Layout::Columns),
        "hl.workspace_rule({ workspace = \"3\", layout = \"lua:columns\" })"
    );
    assert_eq!(
        "grid".parse::<crate::lua::Layout>().unwrap().as_str(),
        "grid"
    );
    assert!("lua:grid".parse::<crate::lua::Layout>().is_err());
}
