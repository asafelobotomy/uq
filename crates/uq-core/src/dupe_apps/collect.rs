//! Reading what is installed, one [`Install`] per package, Flatpak, Snap or AppImage. Only files
//! are read (pacman's local database, Flatpak's deploy folders, the desktop entries); the one
//! command, `pacman -Qmq` for which packages came from outside the repos, is the caller's
//! ([`Sources::foreign`]).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::{Install, Stack, keys};
use crate::desktop_entry::{get_key, read_entry};

/// Where everything is read from. [`Sources::system`] for the real system, a temp tree in tests.
#[derive(Debug, Clone, Default)]
pub struct Sources {
    /// `/var/lib/pacman/local`
    pub pacman_db: PathBuf,
    /// `/`: package file lists are relative to it.
    pub root: PathBuf,
    /// Flatpak installations: `/var/lib/flatpak` (system) and `~/.local/share/flatpak` (user).
    pub flatpak: Vec<(PathBuf, bool)>,
    /// `/var/lib/snapd/desktop/applications`
    pub snap_desktop: PathBuf,
    /// `/snap`
    pub snap_root: PathBuf,
    /// `~/.local/share/applications`: where AppImage tools put their launchers.
    pub user_apps: PathBuf,
    /// Folders AppImages are kept in (`~/Applications`, appOFholding's, and the usual others).
    pub appimage_dirs: Vec<PathBuf>,
    /// Packages that aren't in any repo (`pacman -Qmq`); `None` when that couldn't be asked, and
    /// the packager line decides instead.
    pub foreign: Option<HashSet<String>>,
}

impl Sources {
    pub fn system(home: &Path, data_home: &Path) -> Sources {
        Sources {
            pacman_db: "/var/lib/pacman/local".into(),
            root: "/".into(),
            flatpak: vec![
                ("/var/lib/flatpak".into(), false),
                (data_home.join("flatpak"), true),
            ],
            snap_desktop: "/var/lib/snapd/desktop/applications".into(),
            snap_root: "/snap".into(),
            user_apps: data_home.join("applications"),
            appimage_dirs: ["Applications", "AppImages", "Apps", ".local/bin", "bin"]
                .iter()
                .map(|d| home.join(d))
                .chain([data_home.join("appimages")])
                .collect(),
            foreign: None,
        }
    }

    /// [`Sources::system`] for this session's `$HOME` and `$XDG_DATA_HOME`, with the AUR
    /// packages asked from pacman.
    pub fn from_env() -> Sources {
        let get = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
        let home = PathBuf::from(get("HOME").unwrap_or_else(|| "/".into()));
        let data = get("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
        let mut s = Sources::system(&home, &data);
        s.foreign = pacman_foreign();
        s
    }

    /// The folders whose changes can change the answer, for a watch.
    pub fn watched(&self) -> Vec<PathBuf> {
        let mut v = vec![
            self.root.join("usr/share/applications"),
            self.snap_desktop.clone(),
            self.user_apps.clone(),
        ];
        v.extend(
            self.flatpak
                .iter()
                .map(|(d, _)| d.join("exports/share/applications")),
        );
        v.extend(self.appimage_dirs.iter().cloned());
        v
    }
}

/// `pacman -Qmq`: the installed packages no repo has. `None` without pacman.
pub fn pacman_foreign() -> Option<HashSet<String>> {
    let out = std::process::Command::new("pacman")
        .args(["-Qmq"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    // Exit 1 with no output means "none".
    if !out.status.success() && !out.stdout.is_empty() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
    )
}

/// A launcher worth comparing: an application that shows in menus.
pub(super) struct Launcher {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) icon: String,
    pub(super) wm_class: Option<String>,
    pub(super) exec: Option<String>,
    pub(super) version: Option<String>,
}

pub(super) fn launcher(path: &Path) -> Option<Launcher> {
    let text = std::fs::read_to_string(path).ok()?;
    let e = read_entry(&text);
    let shown = get_key(&text, "Desktop Entry", "NoDisplay").as_deref() != Some("true");
    if e.kind.as_deref() != Some("Application") || e.hidden || !shown {
        return None;
    }
    Some(Launcher {
        id: path.file_stem()?.to_string_lossy().into_owned(),
        name: e.name.unwrap_or_default(),
        icon: e.icon.unwrap_or_default(),
        wm_class: e.wm_class,
        exec: e.exec,
        version: get_key(&text, "Desktop Entry", "X-AppImage-Version"),
    })
}

/// One install from its launchers: the name of the one that best matches `own` (the package or
/// app id), every launcher's keys.
fn install(stack: Stack, id: &str, own: &str, launchers: &[Launcher]) -> Option<Install> {
    let own_key = keys::norm(own);
    let main = launchers
        .iter()
        .find(|l| keys::norm(&l.id) == own_key || keys::id_key(&l.id) == keys::id_key(own))
        .or_else(|| launchers.iter().min_by_key(|l| l.name.len()))?;
    let mut ks: Vec<String> = Vec::new();
    for l in launchers {
        ks.push(keys::norm(&l.name));
        ks.push(keys::id_key(&l.id));
        if let Some(w) = &l.wm_class {
            ks.push(keys::norm(w));
        }
        if matches!(stack, Stack::Repo | Stack::Aur)
            && let Some(p) = l.exec.as_deref().and_then(keys::program)
        {
            ks.push(keys::norm(&p));
        }
    }
    ks.push(keys::package_key(own));
    Some(Install {
        stack,
        id: id.to_string(),
        name: main.name.clone(),
        version: String::new(),
        desktop_id: main.id.clone(),
        icon: main.icon.clone(),
        origin: String::new(),
        verified: false,
        user: false,
        keys: keys::clean(ks),
    })
}

/// The `%KEY%` sections of a pacman `desc` or `files` file.
fn sections(text: &str) -> HashMap<&str, Vec<&str>> {
    let mut out: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut cur = "";
    for line in text.lines() {
        if line.starts_with('%') && line.ends_with('%') && line.len() > 2 {
            cur = line;
            out.entry(cur).or_default();
        } else if !line.is_empty() && !cur.is_empty() {
            out.entry(cur).or_default().push(line);
        }
    }
    out
}

/// Every pacman package that installs a launcher in `usr/share/applications`.
pub fn pacman(src: &Sources) -> Vec<Install> {
    let Ok(rd) = std::fs::read_dir(&src.pacman_db) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for dir in rd.flatten().map(|e| e.path()) {
        let Ok(files) = std::fs::read_to_string(dir.join("files")) else {
            continue;
        };
        let launchers: Vec<Launcher> = sections(&files)
            .remove("%FILES%")
            .unwrap_or_default()
            .into_iter()
            .filter(|f| {
                f.strip_prefix("usr/share/applications/")
                    .is_some_and(|n| n.ends_with(".desktop") && !n.contains('/'))
            })
            .filter_map(|f| launcher(&src.root.join(f)))
            .collect();
        if launchers.is_empty() {
            continue;
        }
        let Ok(desc) = std::fs::read_to_string(dir.join("desc")) else {
            continue;
        };
        let d = sections(&desc);
        let first = |k: &str| d.get(k).and_then(|v| v.first()).copied().unwrap_or("");
        let name = first("%NAME%");
        if name.is_empty() {
            continue;
        }
        let packager = first("%PACKAGER%");
        let aur = match &src.foreign {
            Some(f) => f.contains(name),
            None => !packager.contains("@archlinux.org"),
        };
        let stack = if aur { Stack::Aur } else { Stack::Repo };
        if let Some(mut i) = install(stack, name, name, &launchers) {
            i.version = first("%VERSION%").to_string();
            i.origin = if aur {
                "AUR".into()
            } else if packager.contains("@archlinux.org") {
                "Arch".into()
            } else {
                "repo".into()
            };
            out.push(i);
        }
    }
    out
}

/// The first `<release version="…">` of a metainfo file: the newest, by the spec's order.
fn metainfo_version(xml: &str) -> Option<String> {
    let at = xml.find("<release ")?;
    let tag = &xml[at..at + xml[at..].find('>')?];
    let v = tag.split("version=").nth(1)?;
    let q = v.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    Some(v[1..].split(q).next()?.to_string())
}

/// The remote a Flatpak app was installed from: the one whose refs hold it.
fn flatpak_origin(inst: &Path, app: &str) -> String {
    let remotes = inst.join("repo/refs/remotes");
    std::fs::read_dir(&remotes)
        .into_iter()
        .flatten()
        .flatten()
        .find(|r| r.path().join("app").join(app).exists())
        .map(|r| r.file_name().to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Whether Flathub's catalogue (`appstream.xml`, kept beside the compressed one) marks `app` as
/// published by its own developer.
fn flathub_verified(
    inst: &Path,
    remote: &str,
    app: &str,
    cache: &mut HashMap<PathBuf, String>,
) -> bool {
    let dir = inst.join("appstream").join(remote);
    let Some(arch) = std::fs::read_dir(&dir)
        .ok()
        .and_then(|mut r| r.next())
        .and_then(Result::ok)
    else {
        return false;
    };
    let file = arch.path().join("active/appstream.xml");
    let xml = cache
        .entry(file.clone())
        .or_insert_with(|| std::fs::read_to_string(&file).unwrap_or_default());
    // The component whose Flatpak bundle is this app (its <id> may carry `.desktop`).
    let needle = format!(">app/{app}/");
    let Some(at) = xml.find(&needle) else {
        return false;
    };
    let start = xml[..at].rfind("<component").unwrap_or(0);
    let end = xml[at..].find("</component>").map_or(xml.len(), |e| at + e);
    let comp = &xml[start..end];
    comp.contains(r#"key="flathub::verification::verified">true<"#)
}

/// Every Flatpak app with a launcher, from both installations.
pub fn flatpak(src: &Sources) -> Vec<Install> {
    let mut out = Vec::new();
    let mut catalogues = HashMap::new();
    for (inst, user) in &src.flatpak {
        let Ok(rd) = std::fs::read_dir(inst.join("app")) else {
            continue;
        };
        for app in rd.flatten() {
            let id = app.file_name().to_string_lossy().into_owned();
            let active = app.path().join("current/active");
            let launchers: Vec<Launcher> =
                std::fs::read_dir(active.join("export/share/applications"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "desktop"))
                    .filter_map(|p| launcher(&p))
                    .collect();
            let Some(mut i) = install(Stack::Flatpak, &id, &id, &launchers) else {
                continue;
            };
            let meta = active.join("files/share/metainfo");
            let appdata = active.join("files/share/appdata");
            i.version = [meta, appdata]
                .iter()
                .flat_map(|d| ["metainfo.xml", "appdata.xml"].map(|s| d.join(format!("{id}.{s}"))))
                .find_map(|p| std::fs::read_to_string(p).ok())
                .and_then(|x| metainfo_version(&x))
                .unwrap_or_default();
            i.origin = flatpak_origin(inst, &id);
            i.verified =
                i.origin == "flathub" && flathub_verified(inst, &i.origin, &id, &mut catalogues);
            i.user = *user;
            out.push(i);
        }
    }
    out
}

/// Every Snap with a launcher (`<snap>_<app>.desktop`).
pub fn snap(src: &Sources) -> Vec<Install> {
    let mut by_snap: HashMap<String, Vec<Launcher>> = HashMap::new();
    for p in std::fs::read_dir(&src.snap_desktop)
        .into_iter()
        .flatten()
        .flatten()
    {
        let p = p.path();
        let Some(l) = launcher(&p) else { continue };
        let snap = l.id.split('_').next().unwrap_or(&l.id).to_string();
        by_snap.entry(snap).or_default().push(l);
    }
    let mut out = Vec::new();
    for (name, ls) in by_snap {
        let Some(mut i) = install(Stack::Snap, &name, &name, &ls) else {
            continue;
        };
        i.version =
            std::fs::read_to_string(src.snap_root.join(&name).join("current/meta/snap.yaml"))
                .ok()
                .and_then(|y| {
                    y.lines()
                        .find_map(|l| l.strip_prefix("version:"))
                        .map(|v| v.trim().trim_matches(['\'', '"']).to_string())
                })
                .unwrap_or_default();
        i.origin = "Snap Store".into();
        out.push(i);
    }
    out
}

fn is_appimage(p: &Path) -> bool {
    p.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("appimage"))
}

/// Every AppImage with a launcher in `user_apps`, and every one kept in an AppImage folder.
pub fn appimage(src: &Sources) -> Vec<Install> {
    let mut out: Vec<Install> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for p in std::fs::read_dir(&src.user_apps)
        .into_iter()
        .flatten()
        .flatten()
    {
        let Some(l) = launcher(&p.path()) else {
            continue;
        };
        let Some(prog) = l.exec.as_deref().and_then(keys::program).map(PathBuf::from) else {
            continue;
        };
        if !is_appimage(&prog) || !seen.insert(prog.clone()) {
            continue;
        }
        let file = prog
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let version = l.version.clone();
        let Some(mut i) = install(Stack::AppImage, &prog.to_string_lossy(), &file, &[l]) else {
            continue;
        };
        i.version = version.unwrap_or_else(|| keys::appimage_version(&file));
        i.keys = keys::clean([i.keys.clone(), vec![keys::appimage_key(&file)]].concat());
        i.origin = prog
            .parent()
            .map(|d| d.display().to_string())
            .unwrap_or_default();
        out.push(i);
    }
    for dir in &src.appimage_dirs {
        for p in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = p.path();
            if !is_appimage(&p) || !p.is_file() || !seen.insert(p.clone()) {
                continue;
            }
            let file = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let key = keys::appimage_key(&file);
            out.push(Install {
                stack: Stack::AppImage,
                id: p.to_string_lossy().into_owned(),
                name: keys::appimage_name(&file),
                version: keys::appimage_version(&file),
                desktop_id: String::new(),
                icon: String::new(),
                origin: dir.display().to_string(),
                verified: false,
                user: true,
                keys: keys::clean(vec![key]),
            });
        }
    }
    out
}

/// Everything installed, from every stack.
pub fn all(src: &Sources) -> Vec<Install> {
    let mut v = pacman(src);
    v.extend(flatpak(src));
    v.extend(snap(src));
    v.extend(appimage(src));
    v.extend(super::container::container(src));
    v
}
