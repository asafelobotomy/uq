//! Finding a sound file: freedesktop sound themes (`<data dir>/sounds/<theme>/index.theme`,
//! `stereo/<name>.oga`), their `Inherits=` chains, uQ's fallback names, and the spec's
//! dash-stripping (`message-new-instant`, then `message-new`, then `message`).

use std::path::{Path, PathBuf};

use super::events::event;
use crate::paths::StartupPaths;

/// File types a theme may hold, in the order they are tried.
pub const EXTENSIONS: [&str; 5] = ["oga", "ogg", "wav", "flac", "opus"];

/// The theme every chain ends with: the one most systems have.
pub const FALLBACK_THEME: &str = "freedesktop";

/// The sound theme folder uqd writes the person's own choices into.
pub const CUSTOM_THEME: &str = "uq-custom";

/// Where sound themes are looked up: the user's data folder first, then the system's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Themes {
    pub roots: Vec<PathBuf>,
}

impl Themes {
    pub fn new(roots: Vec<PathBuf>) -> Themes {
        Themes { roots }
    }

    /// `$XDG_DATA_HOME/sounds`, then each `$XDG_DATA_DIRS/sounds`.
    pub fn from_paths(p: &StartupPaths) -> Themes {
        let mut roots = vec![p.data_home.join("sounds")];
        roots.extend(p.data_dirs.iter().map(|d| d.join("sounds")));
        Themes { roots }
    }

    /// The installed theme folders with this name, user's first.
    fn dirs(&self, theme: &str) -> impl Iterator<Item = PathBuf> + '_ {
        let theme = theme.to_string();
        self.roots
            .iter()
            .map(move |r| r.join(&theme))
            .filter(|d| d.is_dir())
    }

    /// Whether a theme with this name is installed.
    pub fn has(&self, theme: &str) -> bool {
        super::settings::valid_pack_id(theme) && self.dirs(theme).next().is_some()
    }

    /// The `Inherits=` list of the first `index.theme` found for `theme`.
    fn inherits(&self, theme: &str) -> Vec<String> {
        self.dirs(theme)
            .find_map(|d| std::fs::read_to_string(d.join("index.theme")).ok())
            .map(|text| parse_inherits(&text))
            .unwrap_or_default()
    }

    /// `theme` and every theme it inherits, breadth first, without repeats and without the
    /// fallback theme (which [`Themes::lookup`] tries last).
    pub fn chain(&self, theme: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut queue = vec![theme.to_string()];
        while let Some(t) = (!queue.is_empty()).then(|| queue.remove(0)) {
            if out.len() >= 16 || t == FALLBACK_THEME || out.contains(&t) {
                continue;
            }
            if !super::settings::valid_pack_id(&t) {
                continue;
            }
            queue.extend(self.inherits(&t));
            out.push(t);
        }
        out
    }

    /// The file for exactly this name in this theme: `stereo/` first, then the theme's top.
    pub fn file_in(&self, theme: &str, name: &str) -> Option<PathBuf> {
        for d in self.dirs(theme) {
            for sub in ["stereo", ""] {
                for ext in EXTENSIONS {
                    let f = d.join(sub).join(format!("{name}.{ext}"));
                    if f.is_file() {
                        return Some(f);
                    }
                }
            }
        }
        None
    }

    /// The file `theme` plays for `name`: each name to try (the name, its uQ fallbacks, then
    /// dash-stripped) in the theme's chain, then the same names in the fallback theme.
    pub fn lookup(&self, theme: &str, name: &str) -> Option<PathBuf> {
        let names = names_to_try(name);
        let mut chain = self.chain(theme);
        chain.push(FALLBACK_THEME.to_string());
        let (own, last) = chain.split_at(chain.len() - 1);
        for group in [own, last] {
            for n in &names {
                for t in group {
                    if let Some(f) = self.file_in(t, n) {
                        return Some(f);
                    }
                }
            }
        }
        None
    }

    /// Every installed sound theme's folder name, sorted, without repeats.
    pub fn installed(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .roots
            .iter()
            .filter_map(|r| std::fs::read_dir(r).ok())
            .flatten()
            .flatten()
            .filter(|e| e.path().join("index.theme").is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| super::settings::valid_pack_id(n))
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

/// The name, uQ's fallbacks for it, then the spec's dash-stripped forms of each, without repeats.
pub fn names_to_try(name: &str) -> Vec<String> {
    let mut base: Vec<&str> = vec![name];
    if let Some(e) = event(name) {
        base.extend(e.fallbacks.iter().copied());
    }
    let mut out: Vec<String> = Vec::new();
    for n in base {
        let mut cur = n.to_string();
        loop {
            if !out.contains(&cur) {
                out.push(cur.clone());
            }
            match cur.rfind('-') {
                Some(i) if i > 0 => cur.truncate(i),
                _ => break,
            }
        }
    }
    // Exact names first: a stripped form never wins over a listed fallback.
    let exact: Vec<String> = std::iter::once(name.to_string())
        .chain(
            event(name)
                .into_iter()
                .flat_map(|e| e.fallbacks.iter().map(|s| s.to_string())),
        )
        .collect();
    let mut ordered: Vec<String> = exact.iter().filter(|n| out.contains(n)).cloned().collect();
    ordered.extend(out.into_iter().filter(|n| !exact.contains(n)));
    ordered.dedup();
    ordered
}

fn parse_inherits(text: &str) -> Vec<String> {
    let mut in_section = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_section = line == "[Sound Theme]";
        } else if in_section && let Some(v) = line.strip_prefix("Inherits=") {
            return v
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect();
        }
    }
    Vec::new()
}

/// Whether `p` is a regular file with a sound extension.
pub fn is_sound_file(p: &Path) -> bool {
    p.is_file()
        && p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}
