//! Telling Electron apps apart, and the flags their fixes add.

use super::{one_fix, s};
use crate::compat::electron::is_electron_path;
use crate::compat::launch::{argv, argv_with};
use serde_json::json;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

fn exe(path: &std::path::Path, body: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn electron_bundles_and_scripts_are_found() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    // A bundled app (Discord, VS Code): a binary beside resources/app.asar, reached by a link.
    exe(&root.join("opt/discord/Discord"), b"\x7fELF");
    fs::create_dir_all(root.join("opt/discord/resources")).unwrap();
    fs::write(root.join("opt/discord/resources/app.asar"), b"asar").unwrap();
    symlink(root.join("opt/discord/Discord"), root.join("discord")).unwrap();
    assert!(is_electron_path(&root.join("discord")));
    // An unpacked app folder counts too.
    exe(&root.join("opt/obs/obsidian"), b"\x7fELF");
    fs::create_dir_all(root.join("opt/obs/resources/app")).unwrap();
    assert!(is_electron_path(&root.join("opt/obs/obsidian")));
    // Arch's system-Electron apps start from a script.
    exe(
        &root.join("bin/foo"),
        b"#!/bin/sh\nexec electron37 /usr/lib/foo/app.asar \"$@\"\n",
    );
    assert!(is_electron_path(&root.join("bin/foo")));
    // Not Electron: a plain binary, a script that doesn't name it, something missing.
    exe(&root.join("bin/gimp"), b"\x7fELF");
    exe(&root.join("bin/tool"), b"#!/bin/sh\nexec python3 -m tool\n");
    assert!(!is_electron_path(&root.join("bin/gimp")));
    assert!(!is_electron_path(&root.join("bin/tool")));
    assert!(!is_electron_path(&root.join("bin/none")));
}

#[test]
fn electron_fix_adds_the_platform_flag() {
    let fix = one_fix(json!({"id": "discord.desktop", "platform": "x11", "scale": 1.5}));
    let got = argv_with(Some(&fix), "discord.desktop", s(&["discord", "%U"]), true).unwrap();
    assert!(
        got.contains(&"ELECTRON_OZONE_PLATFORM_HINT=x11".to_string()),
        "{got:?}"
    );
    assert_eq!(
        got[got.len() - 4..],
        s(&[
            "discord",
            "%U",
            "--ozone-platform=x11",
            "--force-device-scale-factor=1.5"
        ])
    );
    // The same fix for a program that isn't Electron gets no flags.
    let plain = argv_with(Some(&fix), "discord.desktop", s(&["discord"]), false).unwrap();
    assert_eq!(plain.last().unwrap(), "discord");
}

#[test]
fn electron_check_follows_the_program() {
    let t = tempfile::tempdir().unwrap();
    let bin = t.path().join("Slack");
    exe(&bin, b"\x7fELF");
    fs::create_dir_all(t.path().join("resources")).unwrap();
    fs::write(t.path().join("resources/app.asar"), b"asar").unwrap();
    let p = bin.to_string_lossy().to_string();
    let fix = one_fix(json!({"id": "slack.desktop", "platform": "wayland"}));
    let got = argv(Some(&fix), "slack.desktop", vec![p.clone()]).unwrap();
    assert_eq!(
        got[got.len() - 2..],
        [p, "--ozone-platform=wayland".to_string()]
    );
    // A fix with only variables doesn't look at the disk and adds no flag.
    let env_only = one_fix(json!({"id": "slack.desktop", "env": [{"name": "A", "value": "1"}]}));
    let got = argv(
        Some(&env_only),
        "slack.desktop",
        vec![bin.to_string_lossy().to_string()],
    )
    .unwrap();
    assert!(!got.iter().any(|a| a.starts_with("--ozone")), "{got:?}");
}
