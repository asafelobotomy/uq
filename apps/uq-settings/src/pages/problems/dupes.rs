//! Problems › Apps installed more than once (uq_core::dupe_apps): the groups, which copy to
//! keep and why, setting a group aside, and removing a copy. Removing never runs pacman: a
//! package goes to bindaru, which shows what goes with it and asks first; a Flatpak is
//! uninstalled (its data stays); an AppImage and its launchers go to the Trash; a container app
//! goes through `bindaru box remove --entry`. Snaps need
//! root, so the page shows the command instead.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use uq_core::dupe_apps::{self, Group, Install, Record, Sources, Stack};

/// Packages that make up uQ's desktop and its package tools: never offered for removal here.
const CORE: &[&str] = &[
    "uq",
    "uq-bin",
    "uq-git",
    "bindle",
    "bindle-bin",
    "bindaru",
    "bindaru-bin",
];

type Stamps = Vec<(PathBuf, Option<SystemTime>)>;

pub struct Dupes {
    sources: fn() -> Sources,
    state_dir: PathBuf,
    /// The last scan and the folder times it was made from: a scan reads every package's file
    /// list, so it is only made again when one of them changed.
    cache: Mutex<Option<(Stamps, Vec<Group>)>>,
    /// Removes one copy; says what happened.
    remover: fn(&Install, &Sources) -> Result<String, String>,
}

/// When each folder that can change the answer last changed.
fn stamps(src: &Sources) -> Stamps {
    let mut dirs = src.watched();
    dirs.push(src.pacman_db.clone());
    dirs.extend(src.flatpak.iter().map(|(d, _)| d.join("app")));
    dirs.into_iter()
        .map(|d| {
            let t = std::fs::metadata(&d).and_then(|m| m.modified()).ok();
            (d, t)
        })
        .collect()
}

impl Dupes {
    pub fn new(state_dir: PathBuf) -> Dupes {
        Dupes {
            sources: Sources::from_env,
            state_dir,
            cache: Mutex::new(None),
            remover: remove_copy,
        }
    }

    #[cfg(test)]
    pub fn with(
        state_dir: PathBuf,
        sources: fn() -> Sources,
        remover: fn(&Install, &Sources) -> Result<String, String>,
    ) -> Dupes {
        Dupes {
            sources,
            state_dir,
            cache: Mutex::new(None),
            remover,
        }
    }

    fn groups(&self, fresh: bool) -> (Vec<Group>, Sources) {
        let src = (self.sources)();
        let now = stamps(&src);
        let mut cache = self.cache.lock().unwrap();
        if !fresh
            && let Some((s, g)) = cache.as_ref()
            && *s == now
        {
            return (g.clone(), src);
        }
        let g = dupe_apps::scan(&src);
        *cache = Some((now, g.clone()));
        (g, src)
    }

    /// `{groups, ignored}` for the page.
    pub fn state(&self) -> Value {
        let (all, _) = self.groups(false);
        let (shown, ignored) = dupe_apps::listed(all, &Record::load(&self.state_dir));
        json!({ "groups": shown, "ignored": ignored })
    }

    /// Set a group aside (`true`), or bring every one back (`sig` "", `false`).
    pub fn ignore(&self, sig: &str, on: bool) -> Result<(), String> {
        let mut rec = Record::load(&self.state_dir);
        if on {
            if !rec.ignored.iter().any(|s| s == sig) {
                rec.ignored.push(sig.to_string());
            }
        } else if sig.is_empty() {
            rec.ignored.clear();
        } else {
            rec.ignored.retain(|s| s != sig);
        }
        rec.save(&self.state_dir)
            .map_err(|e| format!("couldn't save that: {e}"))
    }

    /// Remove copy `id` of group `sig`, both looked up again (the page's word is not trusted).
    pub fn remove(&self, sig: &str, id: &str) -> Result<String, String> {
        let (groups, src) = self.groups(true);
        let g = groups
            .iter()
            .find(|g| g.sig == sig)
            .ok_or("that app is no longer installed more than once")?;
        let c = g
            .copies
            .iter()
            .find(|c| c.install.id == id)
            .ok_or("that copy is no longer installed")?;
        let out = (self.remover)(&c.install, &src);
        *self.cache.lock().unwrap() = None;
        out
    }
}

/// How long `bindaru box remove` may take (it starts the container first).
const BOX_TIMEOUT: Duration = Duration::from_secs(300);

/// Wait for `child` at most `limit`; kill it after that.
fn wait_for(
    mut child: std::process::Child,
    limit: Duration,
) -> Result<std::process::Output, String> {
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return child.wait_with_output().map_err(|e| e.to_string()),
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("bindaru took too long; try again from bindaru's window".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Spawn `argv` on its own, not waiting for it.
fn spawn(argv: &[&str]) -> Result<(), String> {
    Command::new(argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|e| format!("couldn't start {}: {e}", argv[0]))
}

/// The real remover (see the module notes).
pub fn remove_copy(i: &Install, src: &Sources) -> Result<String, String> {
    match i.stack {
        Stack::Repo | Stack::Aur => {
            if CORE.contains(&i.id.as_str()) {
                return Err(format!(
                    "{} is part of uQ, so it isn't removed from here",
                    i.id
                ));
            }
            if !uq_core::terminals::on_path("bindaru-gui") {
                return Err(
                    "removing packages needs bindaru, uQ's software store: install it with Bindle"
                        .into(),
                );
            }
            spawn(&["bindaru-gui", "--remove", &i.id])?;
            Ok(format!(
                "bindaru opened to remove {}: it shows what goes with it and asks first.",
                i.id
            ))
        }
        Stack::Flatpak => {
            let scope = if i.user { "--user" } else { "--system" };
            let out = Command::new("flatpak")
                .args(["uninstall", "--noninteractive", scope, "--", &i.id])
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("couldn't start flatpak: {e}"))?;
            if out.status.success() {
                return Ok(format!(
                    "Removed the Flatpak {}. Its settings stay in ~/.var/app/{}.",
                    i.name, i.id
                ));
            }
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("flatpak failed");
            Err(last.trim().chars().take(300).collect())
        }
        Stack::Snap => Err(format!(
            "Snaps are removed in a terminal: sudo snap remove {}",
            i.id
        )),
        Stack::Container => {
            if !uq_core::terminals::on_path("bindaru") {
                return Err(
                    "removing container apps needs bindaru 0.1.24 or later: update it with bindleUP"
                        .into(),
                );
            }
            // bindaru takes the launcher's file name; starting the box can take a minute.
            let file = Path::new(&i.id)
                .file_name()
                .ok_or("that container app has no launcher")?
                .to_string_lossy()
                .into_owned();
            let child = Command::new("bindaru")
                .args(["box", "remove", "--entry", &file])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("couldn't start bindaru: {e}"))?;
            let out = wait_for(child, BOX_TIMEOUT)?;
            if out.status.success() {
                return Ok(format!(
                    "Removed {} from the {} container.",
                    i.name, i.origin
                ));
            }
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("bindaru failed");
            Err(last.trim().chars().take(300).collect())
        }
        Stack::AppImage => {
            let file = PathBuf::from(&i.id);
            let launchers = launchers_of(&src.user_apps, &file);
            trash(&file)?;
            for l in &launchers {
                let _ = trash(l);
            }
            Ok(match launchers.len() {
                0 => format!("Moved {} to the Trash.", file.display()),
                _ => format!("Moved {} and its launcher to the Trash.", file.display()),
            })
        }
    }
}

/// The launchers in `apps` that start `file`.
fn launchers_of(apps: &Path, file: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(apps)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            std::fs::read_to_string(p)
                .ok()
                .and_then(|t| uq_core::desktop_entry::get_key(&t, "Desktop Entry", "Exec"))
                .and_then(|e| uq_core::dupe_apps::keys::program(&e))
                .is_some_and(|prog| Path::new(&prog) == file)
        })
        .collect()
}

/// Move `path` to the home Trash (the freedesktop layout), keeping a note of where it was.
pub fn trash(path: &Path) -> Result<(), String> {
    let get = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
    let data = get("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| get("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .ok_or("no home folder")?;
    let now = uq_core::clock::local_fmt(uq_core::clock::now_secs(), "%Y-%m-%dT%H:%M:%S");
    trash_into(&data.join("Trash"), path, &now)
}

/// A path as a `.trashinfo` writes it: bytes other than letters, digits, `/-._~` as `%XX`.
fn encode(p: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::new();
    for &b in p.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn trash_into(trash: &Path, path: &Path, when: &str) -> Result<(), String> {
    let (files, info) = (trash.join("files"), trash.join("info"));
    std::fs::create_dir_all(&files).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    let base = path
        .file_name()
        .ok_or("not a file")?
        .to_string_lossy()
        .into_owned();
    let mut name = base.clone();
    let mut n = 1;
    while files.join(&name).exists() || info.join(format!("{name}.trashinfo")).exists() {
        n += 1;
        name = format!("{base}.{n}");
    }
    let abs = std::fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let note = format!("[Trash Info]\nPath={}\nDeletionDate={when}\n", encode(&abs));
    std::fs::write(info.join(format!("{name}.trashinfo")), note).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&abs, files.join(&name)) {
        let _ = std::fs::remove_file(info.join(format!("{name}.trashinfo")));
        return Err(format!(
            "couldn't move {} to the Trash: {e}",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "dupes_tests.rs"]
mod tests;
