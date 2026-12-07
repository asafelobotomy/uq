//! Window, layer and app rules.

use super::*;

/// Rules from apps (Phase 4 §3.3): romforge's packaged rule with its workspace look, plus one
/// with several patterns and a hostile title, as uqd renders them.
pub(crate) fn app_rules() -> uq_core::lua::AppExtras {
    let text = r#"
[[window_rule]]
id = "romforge.emulators"
class = ["^(retroarch|duckstation-qt|PPSSPPSDL|dolphin-emu|pcsx2-qt|rpcs3|azahar)$"]
workspace = "name:game"
fullscreen = true
[window_rule.workspace_look]
layout = "master"
gaps = 0
animations = false

[[window_rule]]
id = "romforge.tools"
class = ["^romforge$", "^romforge-cli$"]
title = "\"]] hl.exec_cmd(\"x\") --"
workspace = 7
float = true
"#;
    let apps = uq_core::integration::rules::parse_rules(text, "romforge").unwrap();
    let (window, workspace, layouts) =
        uq_core::integration::rules::extras_for(&apps, &BTreeMap::new(), &[]);
    uq_core::lua::AppExtras {
        window,
        workspace,
        layouts,
    }
}

/// F19: each hostile rule is exactly one call, and the payload never runs as code.
#[test]
pub(crate) fn hostile_rules_run_as_one_call_each() {
    let Ok(lua) = which("lua") else {
        eprintln!("skipping: no `lua` on PATH");
        return;
    };
    let reg = ThemeRegistry::load_dir(&repo().join("themes")).unwrap();
    let t = reg.iter().next().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mock = dir.path().join("mock.lua");
    std::fs::write(&mock, self::mock()).unwrap();
    let hostile = hostile_rules();
    let gen_ = emit_generated(
        t,
        &layouts(),
        &hostile,
        &keybinds(),
        &settings(),
        &StartupRender::default(),
    );
    let (p, _) = tree(&dir.path().join("hostile"), &gen_);
    let out = Command::new(&lua)
        .arg(&mock)
        .args([&p.base_lua, &p.generated_lua, &p.user_lua])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = |name: &str| text.lines().filter(|l| *l == name).count();
    // base.lua has rules of its own (the shell's popups animate themselves; password prompts
    // stay out of screen shares).
    let base = std::fs::read_to_string(repo().join("config/hypr/base.lua")).unwrap();
    let base_layer_rules = base.matches("hl.layer_rule(").count();
    let base_window_rules = base.matches("hl.window_rule(").count();
    assert_eq!(
        count("hl.window_rule"),
        // + the modal-dialog tag rule of the Esc hook (esc.lua).
        hostile.window.len() + base_window_rules + 1,
        "{text}"
    );
    assert_eq!(
        count("hl.layer_rule"),
        hostile.layer.len() + base_layer_rules,
        "{text}"
    );
    // base.lua's own hl.exec_cmd calls are expected; the payload is not.
    assert!(!text.contains("hl.exec_cmd:x"), "{text}");
    assert!(!text.contains("hl.exec_cmd:\"x"), "{text}");
}

/// How many `call`s base.lua makes itself (its own window and layer rules, such as uqportal's
/// floating dialogs and the shell's popups).
fn base_rules(call: &str) -> usize {
    std::fs::read_to_string(repo().join("config/hypr/base.lua"))
        .unwrap()
        .matches(call)
        .count()
}

/// The app rules are one `hl.window_rule` call each, and the title never runs as code.
#[test]
pub(crate) fn app_rules_run_as_one_call_each() {
    let Ok(lua) = which("lua") else {
        eprintln!("skipping: no `lua` on PATH");
        return;
    };
    let reg = ThemeRegistry::load_dir(&repo().join("themes")).unwrap();
    let t = reg.iter().next().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mock = dir.path().join("mock.lua");
    std::fs::write(&mock, self::mock()).unwrap();
    let apps = app_rules();
    // Three packaged window rules and the look's no_anim rule.
    assert_eq!(apps.window.len(), 4);
    assert_eq!(apps.workspace.len(), 1);
    let gen_ = emit_generated_with_apps(
        t,
        &layouts(),
        &rules(),
        &apps,
        &Keybinds::default(),
        &settings(),
        &StartupRender::default(),
    );
    let (p, _) = tree(&dir.path().join("apps"), &gen_);
    let out = Command::new(&lua)
        .arg(&mock)
        .args([&p.base_lua, &p.generated_lua, &p.user_lua])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = |name: &str| text.lines().filter(|l| *l == name).count();
    // Four from the rendered config and the Esc hook's modal tag, the rest from base.lua
    // (password prompts, uqportal).
    assert_eq!(
        count("hl.window_rule"),
        rules().window.len() + 4 + 1 + base_rules("hl.window_rule("),
        "{text}"
    );
    assert!(!text.contains("hl.exec_cmd:x"), "{text}");
}

#[test]
#[ignore = "needs Hyprland; CI runs it with --ignored"]
pub(crate) fn app_rules_pass_hyprland_verify() {
    let reg = ThemeRegistry::load_dir(&repo().join("themes")).unwrap();
    let t = reg.iter().next().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let gen_ = emit_generated_with_apps(
        t,
        &layouts(),
        &rules(),
        &app_rules(),
        &Keybinds::default(),
        &settings(),
        &StartupRender::default(),
    );
    let (_, main) = tree(&dir.path().join("apps"), &gen_);
    let out = Command::new("Hyprland")
        .arg("--verify-config")
        .arg("-c")
        .arg(&main)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
}
