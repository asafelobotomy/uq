//! The words two copies of one app share: its name, the last part of its id, its window class,
//! its program. Each is cut to lowercase letters and digits so `org.mozilla.firefox`, `Firefox`
//! and `firefox-bin` all meet at `firefox`. Words too short or too common to name one app are
//! dropped, so unrelated apps don't meet on them.

use crate::desktop_entry::parse_exec;

/// Words that name no app on their own.
const COMMON: &[&str] = &[
    "app",
    "apps",
    "application",
    "desktop",
    "client",
    "gui",
    "qt",
    "gtk",
    "bin",
    "run",
    "apprun",
    "appimage",
    "launcher",
    "electron",
    "java",
    "python",
    "python3",
    "wine",
    "flatpak",
    "snap",
    "env",
    "sh",
    "bash",
    "stable",
    "beta",
    "nightly",
    "git",
    "main",
    "browser",
    "editor",
    "player",
    "viewer",
    "settings",
    "manager",
    "tool",
    "tools",
    "start",
];

/// Lowercase letters and digits only.
pub fn norm(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The part of a reverse-DNS id that names the app: `org.mozilla.firefox` → `firefox`, and the
/// part before a common last word: `org.telegram.desktop` → `telegram`.
pub fn id_key(id: &str) -> String {
    let id = id.strip_suffix(".desktop").unwrap_or(id);
    let parts: Vec<&str> = id.split('.').filter(|p| !p.is_empty()).collect();
    for p in parts.iter().rev() {
        let k = norm(p);
        if !COMMON.contains(&k.as_str()) {
            return k;
        }
    }
    norm(id)
}

/// A package name without the suffixes that mark a build of the same app: `-bin`, `-git`, …
pub fn package_key(name: &str) -> String {
    let mut n = name.to_ascii_lowercase();
    loop {
        let before = n.len();
        for s in [
            "-bin",
            "-git",
            "-appimage",
            "-wayland",
            "-stable",
            "-beta",
            "-nightly",
            "-latest",
            "-desktop",
            "-app",
            "-client",
        ] {
            if let Some(r) = n.strip_suffix(s) {
                n = r.to_string();
            }
        }
        if n.len() == before {
            break;
        }
    }
    id_key(&n)
}

/// The program an `Exec` line runs (after `env` and its settings), as written.
pub fn program(exec: &str) -> Option<String> {
    let argv = parse_exec(exec).ok()?;
    let mut words = argv.into_iter().peekable();
    if words
        .peek()
        .is_some_and(|w| w == "env" || w == "/usr/bin/env")
    {
        words.next();
        while let Some(w) =
            words.next_if(|w| w.starts_with('-') || (w.contains('=') && !w.starts_with('=')))
        {
            if w == "-u" || w == "--unset" || w == "-C" || w == "--chdir" {
                words.next();
            }
        }
    }
    let w = words.next().filter(|w| !w.is_empty())?;
    Some(w)
}

/// The basename of a program path.
fn base(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// Drop empty, short and common words and repeats; programs count by their basename.
pub fn clean(keys: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in keys {
        let k = norm(base(&k));
        if k.len() < 3 || COMMON.contains(&k.as_str()) || k.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// Where an AppImage's file name stops naming the app: the first `-`, `_`, `.` or space before
/// a digit, a `v` and a digit, or an architecture.
fn name_end(stem: &str) -> usize {
    let b = stem.as_bytes();
    for i in 0..b.len() {
        if !matches!(b[i], b'-' | b'_' | b'.' | b' ') {
            continue;
        }
        let rest = &stem[i + 1..];
        let lower = rest.to_ascii_lowercase();
        if rest.starts_with(|c: char| c.is_ascii_digit())
            || (lower.starts_with('v') && lower[1..].starts_with(|c: char| c.is_ascii_digit()))
            || ["x86", "amd64", "aarch64", "arm64", "linux"]
                .iter()
                .any(|a| lower.starts_with(a))
        {
            return i;
        }
    }
    stem.len()
}

fn stem(file: &str) -> &str {
    match file.rsplit_once('.') {
        Some((s, ext)) if ext.eq_ignore_ascii_case("appimage") => s,
        _ => file,
    }
}

/// `Obsidian-1.5.3.AppImage` → `obsidian`.
pub fn appimage_key(file: &str) -> String {
    let s = stem(file);
    norm(&s[..name_end(s)])
}

/// `Obsidian-1.5.3.AppImage` → `Obsidian`.
pub fn appimage_name(file: &str) -> String {
    let s = stem(file);
    s[..name_end(s)].replace(['_', '-'], " ").trim().to_string()
}

/// `Obsidian-1.5.3-x86_64.AppImage` → `1.5.3`; "" when the name has none.
pub fn appimage_version(file: &str) -> String {
    let s = stem(file);
    let rest = s[name_end(s)..].trim_start_matches(['-', '_', '.', ' ']);
    let rest = rest.strip_prefix(['v', 'V']).unwrap_or(rest);
    if !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return String::new();
    }
    rest.split(['-', '_', ' '])
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_packages_meet() {
        assert_eq!(id_key("org.mozilla.firefox"), "firefox");
        assert_eq!(id_key("org.telegram.desktop.desktop"), "telegram");
        assert_eq!(id_key("com.visualstudio.code"), "code");
        assert_eq!(package_key("visual-studio-code-bin"), "visualstudiocode");
        assert_eq!(package_key("obsidian-appimage-bin"), "obsidian");
        assert_eq!(package_key("firefox"), "firefox");
        assert_eq!(package_key("google-chrome-stable"), "googlechrome");
        assert_eq!(package_key("signal-desktop"), "signal");
        assert_eq!(package_key("zoom-client"), "zoom");
    }

    #[test]
    fn programs_skip_env() {
        assert_eq!(
            program("env FOO=1 /opt/x/app %U").as_deref(),
            Some("/opt/x/app")
        );
        assert_eq!(
            program(r#""/home/u/Applications/Obsidian 1.5.AppImage" %u"#).as_deref(),
            Some("/home/u/Applications/Obsidian 1.5.AppImage")
        );
    }

    #[test]
    fn appimage_names() {
        assert_eq!(appimage_key("Obsidian-1.5.3.AppImage"), "obsidian");
        assert_eq!(appimage_version("Obsidian-1.5.3.AppImage"), "1.5.3");
        assert_eq!(
            appimage_key("Bitwarden-2024.6.0-x86_64.AppImage"),
            "bitwarden"
        );
        assert_eq!(
            appimage_version("Bitwarden-2024.6.0-x86_64.AppImage"),
            "2024.6.0"
        );
        assert_eq!(appimage_key("cursor_v0.40.1_x86_64.appimage"), "cursor");
        assert_eq!(appimage_version("cursor_v0.40.1_x86_64.appimage"), "0.40.1");
        assert_eq!(appimage_key("Joplin.AppImage"), "joplin");
        assert_eq!(appimage_version("Joplin.AppImage"), "");
        assert_eq!(appimage_name("Free_CAD-0.21-x86_64.AppImage"), "Free CAD");
    }

    #[test]
    fn common_words_are_dropped() {
        let k = clean(vec![
            "Firefox".into(),
            "/usr/bin/firefox".into(),
            "desktop".into(),
            "qt".into(),
            "".into(),
        ]);
        assert_eq!(k, vec!["firefox"]);
    }
}
