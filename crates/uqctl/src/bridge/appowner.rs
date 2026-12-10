//! `AppOwner` and `Uninstall`: what installed an app of the app menu, and removing it.
//!
//! An app's desktop entry is owned by a pacman package (`pacman -Qqo`), by a Flatpak (the
//! `X-Flatpak` key Flatpak writes into the entries it exports) or by nothing (a launcher the user
//! made). The shell asks `AppOwner [desktop_id]` when its right-click menu opens and offers
//! "Uninstall…" only for a package or a Flatpak that isn't part of uQ itself.
//!
//! `Uninstall [desktop_id]` works the owner out again (the shell's word is never trusted):
//!
//! - a package is handed to bindaru, the store (`bindaru-gui --remove NAME`), which shows what
//!   goes with it and asks before anything is removed. The removal, its password and its safety
//!   checks are bindaru's; uQ never runs pacman to remove anything.
//! - a Flatpak is removed here with `flatpak uninstall --noninteractive` (its data stays), after
//!   the shell's own "Uninstall NAME?" step. Flatpak asks for a password itself when the app is
//!   installed for every user.
//! - an app from another distribution that bindaru runs in one of uQ's boxes (an entry
//!   `uq-ubuntu-*.desktop` or `uq-fedora-*.desktop` in the user's own applications folder whose
//!   `Exec` enters that box) goes the same way as a Flatpak, with `bindaru box remove --entry`.

use super::desktop_entry::{Dirs, binary_exists, get_key};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use uq_core::settings::valid_pinned_id;

/// Packages that make up uQ's own desktop and its package tools: removing one from the app menu
/// would take the desktop (or the way back) with it, so the menu doesn't offer it. bindaru still
/// removes them from its own window, after its heads-up.
const CORE: &[&str] = &[
    "uq",
    "uq-bin",
    "uq-git",
    "bindle",
    "bindle-bin",
    "bindaru",
    "bindaru-bin",
];

/// How long `pacman -Qqo` may take before the menu goes without "Uninstall…".
const QUERY_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a Flatpak or container app removal may take (a password prompt waits on the user).
const FLATPAK_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) enum Owner {
    /// A pacman package; `core` when it is one of [`CORE`].
    Package { name: String, core: bool },
    /// A Flatpak app id, and whether it is installed for this user only.
    Flatpak { app: String, user: bool },
    /// An app bindaru runs in one of uQ's boxes: its entry's file name in the user's folder.
    Container { entry: String },
    /// Nothing that can be removed: a launcher the user made, or an unknown id.
    None,
}

/// uQ's boxes for other distributions' apps (bindaru's `foreign::boxes`).
const BOXES: &[&str] = &["uq-ubuntu", "uq-fedora"];

/// The entry is one bindaru exported from one of uQ's boxes: in the user's own folder, named
/// `<box>-…`, and its `Exec` enters that box.
fn container_entry(dirs: &Dirs, path: &Path, text: &str) -> Option<String> {
    let home = dirs.home.as_ref()?;
    if path.parent() != Some(home.as_path()) {
        return None;
    }
    let file = path.file_name()?.to_str()?;
    let exec = get_key(text, "Desktop Entry", "Exec")?;
    BOXES
        .iter()
        .find(|b| {
            file.starts_with(&format!("{b}-"))
                && exec.contains("distrobox")
                && exec.split_whitespace().any(|w| w == **b)
        })
        .map(|_| file.to_string())
}

impl Owner {
    fn to_json(&self) -> Value {
        match self {
            Owner::Package { name, core } => {
                json!({ "kind": "package", "name": name, "removable": !core })
            }
            Owner::Flatpak { app, user } => {
                json!({ "kind": "flatpak", "name": app, "user": user, "removable": true })
            }
            Owner::Container { entry } => {
                json!({ "kind": "container", "name": entry, "removable": true })
            }
            Owner::None => json!({ "kind": "none", "name": "", "removable": false }),
        }
    }
}

/// A package name as pacman allows it (`alpm`): letters, digits and `@._+-`, not starting with
/// `-` or `.`.
fn valid_package(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with(['-', '.'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._+-".contains(c))
}

/// A Flatpak app id: reverse-DNS, letters, digits, `_`, `-` and dots.
fn valid_flatpak(app: &str) -> bool {
    app.len() <= 255
        && app.split('.').count() >= 2
        && app.split('.').all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

/// The owner of the entry for `id`. `home_flatpak`: the user's Flatpak folder
/// (`~/.local/share/flatpak`); `pacman_owner`: the package that owns a file, if any.
pub(super) fn owner_of(
    dirs: &Dirs,
    id: &str,
    home_flatpak: Option<&Path>,
    pacman_owner: &dyn Fn(&Path) -> Option<String>,
) -> Owner {
    if !valid_pinned_id(id) {
        return Owner::None;
    }
    let Some(path) = dirs.find(id) else {
        return Owner::None;
    };
    let real = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if let Some(entry) = container_entry(dirs, &path, &text) {
        return Owner::Container { entry };
    }
    if let Some(app) = get_key(&text, "Desktop Entry", "X-Flatpak")
        .map(|a| a.trim().to_string())
        .filter(|a| valid_flatpak(a))
    {
        let user = home_flatpak.is_some_and(|h| real.starts_with(h) || path.starts_with(h));
        return Owner::Flatpak { app, user };
    }
    // The path as found, then where a symlink leads: pacman owns one or the other.
    let mut tried: Vec<PathBuf> = vec![path.clone()];
    if real != path {
        tried.push(real);
    }
    for p in tried {
        if let Some(name) = pacman_owner(&p).filter(|n| valid_package(n)) {
            let core = CORE.contains(&name.as_str());
            return Owner::Package { name, core };
        }
    }
    Owner::None
}

/// `pacman -Qqo FILE`: the package that owns it, or None (not owned, no pacman, too slow).
fn pacman_owner(path: &Path) -> Option<String> {
    let mut child = std::process::Command::new("pacman")
        .args(["-Qqo", "--"])
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) | Err(_) => return None,
            Ok(None) if start.elapsed() > QUERY_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
    let mut out = String::new();
    std::io::Read::read_to_string(child.stdout.as_mut()?, &mut out).ok()?;
    out.lines().next().map(|l| l.trim().to_string())
}

fn home_flatpak() -> Option<PathBuf> {
    let get = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
    get("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| get("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map(|d| d.join("flatpak"))
}

fn id_arg(call: &str, args: &[Value]) -> Result<String, String> {
    match args {
        [Value::String(id)] if valid_pinned_id(id) => Ok(id.clone()),
        _ => Err(format!("{call} takes one desktop id")),
    }
}

async fn find_owner(id: String) -> Owner {
    tokio::task::spawn_blocking(move || {
        owner_of(
            &Dirs::from_env(),
            &id,
            home_flatpak().as_deref(),
            &pacman_owner,
        )
    })
    .await
    .unwrap_or(Owner::None)
}

pub async fn app_owner(args: &[Value]) -> Result<Value, String> {
    let id = id_arg("AppOwner", args)?;
    Ok(find_owner(id).await.to_json())
}

/// What `Uninstall` runs for an owner: the argv, and whether to wait for it (a Flatpak removal
/// is reported when it ends; bindaru's window takes over and reports itself).
pub(super) fn uninstall_argv(owner: &Owner) -> Result<(Vec<String>, bool), String> {
    match owner {
        Owner::Package { core: true, name } => Err(format!(
            "{name} is part of uQ: remove it from bindaru if you really mean to"
        )),
        Owner::Package { name, .. } => Ok((
            vec!["bindaru-gui".into(), "--remove".into(), name.clone()],
            false,
        )),
        Owner::Flatpak { app, user } => Ok((
            vec![
                "flatpak".into(),
                "uninstall".into(),
                "--noninteractive".into(),
                if *user { "--user" } else { "--system" }.into(),
                "--".into(),
                app.clone(),
            ],
            true,
        )),
        Owner::Container { entry } => Ok((
            ["bindaru", "box", "remove", "--entry", entry.as_str()]
                .map(String::from)
                .to_vec(),
            true,
        )),
        Owner::None => Err("nothing installed this app, so there is nothing to uninstall".into()),
    }
}

pub async fn uninstall(args: &[Value]) -> Result<Value, String> {
    let id = id_arg("Uninstall", args)?;
    let owner = find_owner(id).await;
    let (argv, wait) = uninstall_argv(&owner)?;
    if !binary_exists(&argv[0]) {
        return Err(match argv[0].as_str() {
            "bindaru-gui" | "bindaru" => {
                "uninstalling needs bindaru, uQ's software store: install it with Bindle".into()
            }
            other => format!("{other} isn't installed"),
        });
    }
    if !wait {
        super::opener::open_argv(&argv, Some("bindaru"))?;
        return Ok(json!({ "handed_to": "bindaru" }));
    }
    let run = tokio::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output();
    let out = tokio::time::timeout(FLATPAK_TIMEOUT, run)
        .await
        .map_err(|_| format!("removing the app with {} took too long", argv[0]))?
        .map_err(|e| format!("could not start {} ({})", argv[0], e.kind()))?;
    if out.status.success() {
        return Ok(json!({ "removed": true }));
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let last = err
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("the removal failed")
        .trim();
    Err(last.chars().take(300).collect())
}

#[cfg(test)]
#[path = "appowner_tests.rs"]
mod tests;
