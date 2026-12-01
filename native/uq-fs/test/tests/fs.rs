//! uq_fs.rs, as an app would use it.
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use uq_fs_test::*;

static SEQ: AtomicU32 = AtomicU32::new(0);

/// A folder of this test's own, removed when it goes out of scope.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("uq-fs-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| OsString::from(v))
    }
}

#[test]
fn the_version_is_the_headers() {
    let first = include_str!("../../uq_fs.rs").lines().next().unwrap();
    assert_eq!(first, format!("//! uq-fs {VERSION}"));
}

#[test]
fn a_new_file_is_written_whole_with_its_folders_and_no_temp_file() {
    let s = Scratch::new();
    let file = s.path("a/b/settings.toml");
    write_atomic(&file, b"one = 1\n").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"one = 1\n");
    assert_eq!(names(file.parent().unwrap()), ["settings.toml"]);
}

#[test]
fn a_replaced_file_keeps_its_permissions() {
    let s = Scratch::new();
    let file = s.path("secret");
    fs::write(&file, "old").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    write_atomic(&file, b"new").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"new");
    assert_eq!(mode(&file), 0o640);
    assert_eq!(names(&s.0), ["secret"]);
}

#[test]
fn a_mode_is_set_exactly_on_new_and_replaced_files() {
    let s = Scratch::new();
    let file = s.path("token");
    write_atomic_mode(&file, b"1", 0o600).unwrap();
    assert_eq!(mode(&file), 0o600);
    write_atomic_mode(&file, b"2", 0o644).unwrap();
    assert_eq!(mode(&file), 0o644);
    assert_eq!(fs::read(&file).unwrap(), b"2");
    // Read-only for everyone is still written.
    write_atomic_mode(&file, b"3", 0o444).unwrap();
    assert_eq!(mode(&file), 0o444);
    assert_eq!(fs::read(&file).unwrap(), b"3");
}

#[test]
fn a_symlink_is_replaced_and_its_target_left_alone() {
    let s = Scratch::new();
    let target = s.path("target");
    let link = s.path("link");
    fs::write(&target, "theirs").unwrap();
    symlink(&target, &link).unwrap();
    write_atomic(&link, b"ours").unwrap();
    assert!(
        !fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(&link).unwrap(), b"ours");
    assert_eq!(fs::read(&target).unwrap(), b"theirs");
}

#[test]
fn a_failed_write_leaves_the_old_file_and_no_temp_file() {
    let s = Scratch::new();
    // The target is a folder with something in it, so the rename fails.
    let file = s.path("busy");
    fs::create_dir_all(file.join("inside")).unwrap();
    assert!(write_atomic(&file, b"x").is_err());
    assert_eq!(names(&s.0), ["busy"]);
    assert!(write_atomic(Path::new("/"), b"x").is_err(), "no file name");
}

#[test]
fn writers_at_the_same_time_never_mix_their_contents() {
    let s = Scratch::new();
    let file = s.path("shared");
    let threads: Vec<_> = (0..8u8)
        .map(|n| {
            let file = file.clone();
            std::thread::spawn(move || {
                for _ in 0..50 {
                    write_atomic(&file, &vec![b'a' + n; 4096]).unwrap();
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let got = fs::read(&file).unwrap();
    assert_eq!(got.len(), 4096);
    assert!(got.iter().all(|b| *b == got[0]));
    assert_eq!(names(&s.0), ["shared"]);
}

#[test]
fn programs_are_found_like_a_shell_finds_them() {
    let s = Scratch::new();
    for dir in ["first", "second"] {
        fs::create_dir_all(s.path(dir)).unwrap();
    }
    let tool = s.path("second/tool");
    fs::write(&tool, "#!/bin/sh\n").unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    // Not executable, and a folder of the same name: neither counts.
    fs::write(s.path("first/tool"), "").unwrap();
    fs::set_permissions(s.path("first/tool"), fs::Permissions::from_mode(0o644)).unwrap();
    fs::create_dir_all(s.path("first/folder")).unwrap();
    let path_var =
        std::env::join_paths([PathBuf::new(), s.path("first"), s.path("second")]).unwrap();

    assert_eq!(find_on_path_in("tool", &path_var), Some(tool.clone()));
    assert_eq!(find_on_path_in("folder", &path_var), None);
    assert_eq!(find_on_path_in("missing", &path_var), None);
    assert_eq!(find_on_path_in("", &path_var), None);
    assert_eq!(find_on_path_in("tool", OsStr::new("")), None);
    // With a slash it is a path, checked itself.
    let direct = tool.to_str().unwrap();
    assert_eq!(find_on_path_in(direct, OsStr::new("")), Some(tool));
    assert_eq!(
        find_on_path_in(s.path("first/tool").to_str().unwrap(), &path_var),
        None
    );
    assert!(on_path("sh"));
    assert!(!on_path("uq-fs-no-such-program"));
}

#[test]
fn base_folders_follow_the_xdg_rules() {
    let home = [("HOME", "/home/u")];
    assert_eq!(
        base_dir_from(Base::Config, &env(&home)),
        Some("/home/u/.config".into())
    );
    assert_eq!(
        base_dir_from(Base::Data, &env(&home)),
        Some("/home/u/.local/share".into())
    );
    assert_eq!(
        base_dir_from(Base::State, &env(&home)),
        Some("/home/u/.local/state".into())
    );
    assert_eq!(
        base_dir_from(Base::Cache, &env(&home)),
        Some("/home/u/.cache".into())
    );

    let set = [
        ("HOME", "/home/u"),
        ("XDG_CONFIG_HOME", "/cfg"),
        ("XDG_STATE_HOME", "relative"),
    ];
    assert_eq!(base_dir_from(Base::Config, &env(&set)), Some("/cfg".into()));
    assert_eq!(
        base_dir_from(Base::State, &env(&set)),
        Some("/home/u/.local/state".into()),
        "a relative value is ignored"
    );

    assert_eq!(base_dir_from(Base::Cache, &env(&[])), None);
    assert_eq!(base_dir_from(Base::Cache, &env(&[("HOME", "")])), None);
    assert_eq!(
        base_dir_from(Base::Cache, &env(&[("XDG_CACHE_HOME", "/c")])),
        Some("/c".into())
    );
}

#[test]
fn the_runtime_folder_has_no_fallback() {
    assert_eq!(
        runtime_dir_from(&env(&[("XDG_RUNTIME_DIR", "/run/user/1000")])),
        Some("/run/user/1000".into())
    );
    assert_eq!(
        runtime_dir_from(&env(&[("XDG_RUNTIME_DIR", "run"), ("HOME", "/home/u")])),
        None
    );
    assert_eq!(runtime_dir_from(&env(&[("HOME", "/home/u")])), None);
}

#[test]
fn data_folders_are_listed_once_in_order() {
    let paths = |pairs: &[(&str, &str)]| -> Vec<String> {
        data_dirs_from(&env(pairs))
            .iter()
            .map(|p| p.display().to_string())
            .collect()
    };
    assert_eq!(
        paths(&[("HOME", "/home/u")]),
        ["/home/u/.local/share", "/usr/local/share", "/usr/share"]
    );
    assert_eq!(
        paths(&[("HOME", "/home/u"), ("XDG_DATA_DIRS", "")]),
        ["/home/u/.local/share", "/usr/local/share", "/usr/share"]
    );
    assert_eq!(
        paths(&[
            ("HOME", "/home/u"),
            ("XDG_DATA_HOME", "/d"),
            ("XDG_DATA_DIRS", "/a:rel:/d:/b:/a")
        ]),
        ["/d", "/a", "/b"]
    );
    assert_eq!(paths(&[]), ["/usr/local/share", "/usr/share"]);
}

#[test]
fn percent_escapes_decode_and_bad_ones_stay() {
    assert_eq!(
        percent_decode_str("My%20Game%2Fv1.AppImage"),
        "My Game/v1.AppImage"
    );
    assert_eq!(percent_decode_str("caf%C3%A9 %e2%9c%93"), "café ✓");
    assert_eq!(percent_decode_str("a+b"), "a+b");
    assert_eq!(percent_decode_str("100%"), "100%");
    assert_eq!(percent_decode_str("%4"), "%4");
    assert_eq!(percent_decode_str("%zz%41"), "%zzA");
    assert_eq!(percent_decode_str("%%41"), "%A");
    assert_eq!(percent_decode_str(""), "");
    assert_eq!(percent_decode(b"%ff%00x"), [0xff, 0x00, b'x']);
    assert_eq!(percent_decode_str("%ff"), "\u{fffd}");
}
