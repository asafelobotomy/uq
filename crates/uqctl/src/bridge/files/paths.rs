//! look=see>do_'s typed paths: `/etc/fstab`, `~/Documents/`, `$HOME/x`, `file:///…` or a path under
//! the home folder (`Documents/Taxes`) opens that file in its default app or that folder in the
//! file manager.
//!
//! While a path is being typed, the rows are the folder's entries that fit what is typed so far
//! (the completions, folders first), each titled as the path to type (`~/Documents/`), so the
//! shell's Tab can fill it in. A path that exists is the top hit. Hidden entries only show once a
//! `.` is typed. Nothing is opened here: the rows go through the same `Activate` as other files.

use super::super::desktop_entry::Dirs;
use super::{Kind, ProviderItem};
use std::path::{Component, Path, PathBuf};
use uq_core::mimeapps;

/// The group's provider id (a `files:` one, so the Files preference switches and orders it).
pub const PROVIDER: &str = "files:path";
pub const NAME: &str = "Go to · Tab completes";
/// Rows shown for one query.
pub const MAX_ROWS: usize = 8;
/// A folder's entries are read up to here; beyond it the listing is cut short.
const MAX_READ: usize = 20_000;
const MAX_LEN: usize = 4096;

/// A typed path, split into the folder to list and the start of a name in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    /// The folder whose entries complete the path.
    pub dir: PathBuf,
    /// What is typed of the entry's name; empty when the path ends in `/` (the folder itself).
    pub prefix: String,
    /// Whether it was typed as a path (`/`, `~`, `$HOME`, `file://`), not just found under home:
    /// then nothing else is searched for.
    pub explicit: bool,
    home: PathBuf,
}

/// `p` without `.` and `..` parts (`..` at the root stays at the root).
fn normalise(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    if out.as_os_str().is_empty() {
        out.push("/");
    }
    out
}

/// The path in `query`, if it is one. `home` is the user's home folder.
pub fn parse(query: &str, home: &Path) -> Option<Typed> {
    let q = query.trim();
    if q.is_empty() || q.len() > MAX_LEN || q.contains('\0') || !home.is_absolute() {
        return None;
    }
    let (full, explicit, folder) = if q == "~" || q == "$HOME" {
        (home.to_path_buf(), true, true)
    } else if let Some(rest) = q.strip_prefix("~/").or_else(|| q.strip_prefix("$HOME/")) {
        (home.join(rest), true, q.ends_with('/'))
    } else if q.starts_with("file://") {
        let p = reqwest::Url::parse(q).ok()?.to_file_path().ok()?;
        (p, true, q.ends_with('/'))
    } else if q.starts_with('/') {
        (PathBuf::from(q), true, q.ends_with('/'))
    } else {
        // Under the home folder: only when it has a `/` and starts with a folder that is there.
        let (first, _) = q.split_once('/')?;
        if q.contains("://") || first.is_empty() || first == "." || first == ".." {
            return None;
        }
        if !home.join(first).is_dir() {
            return None;
        }
        (home.join(q), false, q.ends_with('/'))
    };
    let home = home.to_path_buf();
    // A lone `.` after a folder starts a hidden name; it isn't the folder itself.
    if q.ends_with("/.") {
        return Some(Typed {
            dir: normalise(&full),
            prefix: ".".into(),
            explicit,
            home,
        });
    }
    let full = normalise(&full);
    if folder || full == Path::new("/") {
        return Some(Typed {
            dir: full,
            prefix: String::new(),
            explicit,
            home,
        });
    }
    let prefix = full.file_name()?.to_str()?.to_string();
    Some(Typed {
        dir: full.parent()?.to_path_buf(),
        prefix,
        explicit,
        home,
    })
}

/// How a path is written in a row and typed back: `~` for home, a `/` after a folder.
fn shown(path: &Path, is_dir: bool, home: &Path) -> Option<String> {
    let mut s = match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.to_str()?),
        Err(_) => path.to_str()?.to_string(),
    };
    if is_dir && !s.ends_with('/') {
        s.push('/');
    }
    Some(s)
}

fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Folder => "Folder",
        Kind::Document => "Document",
        Kind::Image => "Image",
        Kind::Audio => "Audio",
        Kind::Video => "Video",
        Kind::Code => "Code",
        Kind::Archive => "Archive",
        Kind::Other | Kind::System => "File",
    }
}

fn row(path: &Path, is_dir: bool, score: f64, t: &Typed, manager: &str) -> Option<ProviderItem> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("/");
    let kind = if is_dir {
        Kind::Folder
    } else {
        Kind::of_file(name)
    };
    let subtitle = match (is_dir, manager.is_empty()) {
        (true, false) => format!("Folder, opens in {manager}"),
        _ => kind_word(kind).to_string(),
    };
    Some(ProviderItem {
        id: path.to_str()?.to_string(),
        title: shown(path, is_dir, &t.home)?,
        subtitle,
        icon: kind.icon().into(),
        score,
        actions: Vec::new(),
        pending: false,
    })
}

/// How well an entry's name fits what is typed: 0 the same, 1 starts with it, 2 starts with it
/// in another case, 3 holds it (not for a hidden name's `.`); None when it doesn't fit.
fn fit(name: &str, prefix: &str) -> Option<u8> {
    if name == prefix {
        return Some(0);
    }
    if name.starts_with(prefix) {
        return Some(1);
    }
    let (n, p) = (name.to_lowercase(), prefix.to_lowercase());
    if n.starts_with(&p) {
        Some(2)
    } else if !p.starts_with('.') && n.contains(&p) {
        Some(3)
    } else {
        None
    }
}

/// The rows for a typed path: the folder itself when it ends in `/`, then the entries that fit,
/// best fit first, folders before files, by name. `manager` names the file manager ("" when
/// unknown). Reads one folder; call it off the async threads.
pub fn rows(t: &Typed, manager: &str) -> Vec<ProviderItem> {
    let mut out = Vec::new();
    if t.prefix.is_empty() {
        if !t.dir.is_dir() {
            return out;
        }
        out.extend(row(&t.dir, true, 1.0, t, manager));
    }
    let Ok(rd) = std::fs::read_dir(&t.dir) else {
        return out;
    };
    let hidden_ok = t.prefix.starts_with('.');
    // (fit, a file, lowercased name, name, is_dir)
    let mut found: Vec<(u8, bool, String, String, bool)> = Vec::new();
    for e in rd.flatten().take(MAX_READ) {
        let name = e.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') && !hidden_ok {
            continue;
        }
        let Some(f) = fit(name, &t.prefix) else {
            continue;
        };
        let Ok(ft) = e.file_type() else { continue };
        let (is_dir, is_file) = if ft.is_symlink() {
            match std::fs::metadata(e.path()) {
                Ok(m) => (m.is_dir(), m.is_file()),
                Err(_) => continue,
            }
        } else {
            (ft.is_dir(), ft.is_file())
        };
        if is_dir || is_file {
            found.push((f, !is_dir, name.to_lowercase(), name.to_string(), is_dir));
        }
    }
    found.sort();
    for (f, _, _, name, is_dir) in found {
        if out.len() >= MAX_ROWS {
            break;
        }
        // What was typed exists: the top hit. The rest keep their order, under any app's name.
        let score = if f == 0 {
            1.0
        } else {
            0.8 - out.len() as f64 * 0.01
        };
        out.extend(row(&t.dir.join(&name), is_dir, score, t, manager));
    }
    out
}

/// The file manager folders open in: the default for `inode/directory`, as `(name, program)`.
/// With no default set, Dolphin when it is installed (`xdg-open` could pick any app that says it
/// opens folders, an editor for one). `program` is None when `xdg-open` should decide.
pub fn manager() -> (String, Option<&'static str>) {
    let set = manager_id()
        .map(|id| super::super::defaultapps::app(&Dirs::from_env(), &id))
        .and_then(|app| Some(app.get("name")?.as_str()?.to_string()));
    match set {
        Some(name) => (name, None),
        None if super::on_path("dolphin").is_some() => ("Dolphin".into(), Some("dolphin")),
        None => (String::new(), None),
    }
}

/// The desktop file id of the default app for folders, when one is set.
pub fn manager_id() -> Option<String> {
    mimeapps::lookup(
        &mimeapps::user_file(),
        &mimeapps::system_files(),
        "inode/directory",
    )
}

#[cfg(test)]
mod tests;
