//! Apps installed more than once, from different stacks: Arch's repos or the AUR, Flatpak, Snap
//! and AppImages. Two copies of one app waste space, fight over file types and the app menu, and
//! the older one is easy to start by mistake. uqd announces a new pair once (uqd
//! `dupe_apps.rs`); Settings › Problems lists every group with the copy worth keeping
//! ([`pick`]) and why, and offers to remove the others.
//!
//! Copies are matched on the words they share ([`keys`]) and only across stacks: a repo package
//! and an AUR package count as one stack, since pacman already keeps them from clashing.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub mod collect;
pub mod container;
pub mod keys;
pub mod pick;
pub mod version;

pub use collect::Sources;

/// Where a copy came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stack {
    Repo,
    Aur,
    Flatpak,
    Snap,
    AppImage,
    /// An app exported from a Distrobox container (bindaru's `uq-ubuntu` / `uq-fedora` boxes
    /// for .deb and .rpm apps).
    Container,
}

impl Stack {
    /// Repo and AUR packages are one stack: pacman stops them clashing on its own.
    pub fn family(self) -> u8 {
        match self {
            Stack::Repo | Stack::Aur => 0,
            Stack::Flatpak => 1,
            Stack::Snap => 2,
            Stack::AppImage => 3,
            Stack::Container => 4,
        }
    }

    /// How people name it: "from Arch's repos", "a Flatpak", …
    pub fn label(self) -> &'static str {
        match self {
            Stack::Repo => "package from the repos",
            Stack::Aur => "package from the AUR",
            Stack::Flatpak => "Flatpak",
            Stack::Snap => "Snap",
            Stack::AppImage => "AppImage",
            Stack::Container => "app in a container",
        }
    }
}

/// One installed copy of an app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Install {
    pub stack: Stack,
    /// The package name, Flatpak app id, snap name, AppImage path or a container app's launcher.
    pub id: String,
    pub name: String,
    /// As the stack writes it; "" when unknown.
    pub version: String,
    /// The launcher's desktop id, without `.desktop`; "" for a bare AppImage.
    pub desktop_id: String,
    pub icon: String,
    /// "Arch", "AUR", a Flatpak remote, "Snap Store", an AppImage's folder or a container's name.
    pub origin: String,
    /// Flathub says its own developer publishes it.
    pub verified: bool,
    /// Installed for this user only (Flatpak `--user`, AppImages).
    pub user: bool,
    #[serde(skip)]
    pub keys: Vec<String>,
}

impl Install {
    /// What stays the same across updates: the stack and the id (an AppImage's name key, as its
    /// file name changes with each version).
    pub fn stable_id(&self) -> String {
        let id = match self.stack {
            Stack::AppImage => self
                .keys
                .first()
                .cloned()
                .unwrap_or_else(|| self.id.clone()),
            Stack::Container => format!("{}:{}", self.origin, self.desktop_id),
            _ => self.id.clone(),
        };
        format!(
            "{}:{id}",
            serde_json::to_value(self.stack)
                .unwrap()
                .as_str()
                .unwrap_or("")
        )
    }
}

/// Copies of one app from two or more stacks, best first.
#[derive(Debug, Clone, Serialize)]
pub struct Group {
    /// The stable ids of the copies, sorted and joined by `|`: what "ignore" and "announced"
    /// remember.
    pub sig: String,
    pub name: String,
    pub copies: Vec<Copy>,
}

/// A copy in a group, with what [`pick`] made of it.
#[derive(Debug, Clone, Serialize)]
pub struct Copy {
    #[serde(flatten)]
    pub install: Install,
    pub label: &'static str,
    pub best: bool,
    pub score: i32,
    /// Plain sentences: why it is (or isn't) the one to keep.
    pub why: Vec<String>,
}

fn find(parent: &mut [usize], i: usize) -> usize {
    let mut r = i;
    while parent[r] != r {
        r = parent[r];
    }
    let mut i = i;
    while parent[i] != r {
        let n = parent[i];
        parent[i] = r;
        i = n;
    }
    r
}

/// Group `all` into apps installed from more than one stack, each ranked by [`pick::rank`].
pub fn groups(all: Vec<Install>) -> Vec<Group> {
    let mut parent: Vec<usize> = (0..all.len()).collect();
    let mut by_key: HashMap<&str, usize> = HashMap::new();
    for (i, inst) in all.iter().enumerate() {
        for k in &inst.keys {
            match by_key.get(k.as_str()) {
                Some(&j) => {
                    let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                    parent[a] = b;
                }
                None => {
                    by_key.insert(k, i);
                }
            }
        }
    }
    let mut sets: HashMap<usize, Vec<Install>> = HashMap::new();
    for (i, inst) in all.iter().enumerate() {
        let r = find(&mut parent, i);
        sets.entry(r).or_default().push(inst.clone());
    }
    let mut out: Vec<Group> = sets
        .into_values()
        .filter(|s| {
            let mut fams: Vec<u8> = s.iter().map(|i| i.stack.family()).collect();
            fams.sort_unstable();
            fams.dedup();
            fams.len() >= 2
        })
        .map(pick::rank)
        .collect();
    out.sort_by_key(|g| g.name.to_lowercase());
    out
}

/// Scan everything in `src` and group it.
pub fn scan(src: &Sources) -> Vec<Group> {
    groups(collect::all(src))
}

/// The groups in `all` the person hasn't set aside, and how many they have.
pub fn listed(all: Vec<Group>, rec: &Record) -> (Vec<Group>, usize) {
    let (ignored, shown): (Vec<Group>, Vec<Group>) =
        all.into_iter().partition(|g| rec.ignored.contains(&g.sig));
    (shown, ignored.len())
}

/// What the person told uQ about duplicates, and what uqd already announced:
/// `~/.local/state/uq/duplicate-apps.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Groups the person keeps on purpose: never listed as a problem or announced.
    #[serde(default)]
    pub ignored: Vec<String>,
    /// Groups uqd has announced.
    #[serde(default)]
    pub announced: Vec<String>,
}

impl Record {
    pub fn path(state_dir: &std::path::Path) -> PathBuf {
        state_dir.join("duplicate-apps.json")
    }

    /// The saved record; an empty one when there is none or it can't be read.
    pub fn load(state_dir: &std::path::Path) -> Record {
        std::fs::read_to_string(Self::path(state_dir))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, state_dir: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(state_dir)?;
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::atomic::atomic_write(&Self::path(state_dir), &text)
    }
}

#[cfg(test)]
#[path = "dupe_apps/tests.rs"]
mod tests;
