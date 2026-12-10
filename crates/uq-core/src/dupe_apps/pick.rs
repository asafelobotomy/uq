//! Which copy to keep. Each copy earns points, and says why in plain words:
//!
//! - the newest version: 3 (only when the versions differ);
//! - where it came from: Arch's own repos 3 (checked and signed by Arch, updated with the
//!   system), a Flatpak its developer publishes on Flathub 3, another Flathub app 2, another
//!   Flatpak remote, the Snap Store or the AUR 1 (a recipe nobody reviews first), an AppImage 0
//!   (unsigned, and nothing updates it unless appOFholding manages it), an app in a container 0
//!   (another distribution's package, updated only inside its container);
//! - a sandbox (Flatpak, Snap): 1;
//! - one of uQ's own apps installed as a package: 4, as that is the copy bindleUP keeps up to
//!   date and that fits uQ.
//!
//! A tie goes to the stack higher in [`PREFER`].

use std::cmp::Ordering;

use super::version::{compare, upstream};
use super::{Copy, Group, Install, Stack};

/// uQ's own apps, as their packages and Flatpak ids name them.
pub const OWN: &[&str] = &[
    "uq",
    "bindle",
    "noti-fi",
    "emobie",
    "appofholding",
    "romforge",
    "scale_tail",
    "crumbs",
    "scdr",
    "xzram",
    "hauler",
    "kyko",
    "oysterav",
    "av-morning-star",
    "bindaru",
    "uqview",
    "reelo",
    "uqportal",
    "uqbit",
    "uqword",
    "uqtasks",
    "uqexec",
    "qview",
];
/// Flatpak ids of uQ's own apps start with this.
pub const OWN_FLATPAK: &str = "io.github.asafelobotomy.";

/// Tie-break order.
const PREFER: [Stack; 5] = [
    Stack::Repo,
    Stack::Flatpak,
    Stack::Aur,
    Stack::Snap,
    Stack::AppImage,
];

fn is_own(i: &Install) -> bool {
    let base = super::keys::package_key(&i.id);
    i.id.starts_with(OWN_FLATPAK) || OWN.iter().any(|o| super::keys::norm(o) == base)
}

/// Points for where `i` came from, and the sentence that says so.
fn source(i: &Install) -> (i32, String) {
    match i.stack {
        Stack::Repo if i.origin == "Arch" => (
            3,
            "From Arch's own repos: checked and signed by Arch, and updated with the rest of the system.".into(),
        ),
        Stack::Repo => (
            2,
            "From a package repo: signed, and updated with the rest of the system.".into(),
        ),
        Stack::Aur => (
            1,
            "Built from an AUR recipe, which anyone can publish and nobody reviews first.".into(),
        ),
        Stack::Flatpak if i.verified => (
            3,
            "From Flathub, published by the app's own developer.".into(),
        ),
        Stack::Flatpak if i.origin == "flathub" => (
            2,
            "From Flathub, packaged by volunteers rather than the app's developer.".into(),
        ),
        Stack::Flatpak => (
            1,
            format!("A Flatpak from \"{}\", not Flathub.", if i.origin.is_empty() { "an unknown source" } else { &i.origin }),
        ),
        Stack::Snap => (1, "From the Snap Store.".into()),
        Stack::Container => (
            0,
            format!("Another distribution's package in the \"{}\" container: it updates only inside the container, and starts slower.", i.origin),
        ),
        Stack::AppImage => (
            0,
            "An AppImage: nothing checks it's genuine, and it only updates if appOFholding manages it.".into(),
        ),
    }
}

fn sandboxed(s: Stack) -> bool {
    matches!(s, Stack::Flatpak | Stack::Snap)
}

/// Rank one group's installs: the best first, each with its score and reasons.
pub fn rank(installs: Vec<Install>) -> Group {
    let newest = installs
        .iter()
        .map(|i| i.version.as_str())
        .max_by(|a, b| compare(a, b))
        .unwrap_or("")
        .to_string();
    let versions_differ = installs
        .iter()
        .any(|i| compare(&i.version, &newest) != Ordering::Equal);
    let mut copies: Vec<Copy> = installs
        .into_iter()
        .map(|i| {
            let mut score = 0;
            let mut why = Vec::new();
            if is_own(&i) && matches!(i.stack, Stack::Repo | Stack::Aur) {
                score += 4;
                why.push("One of uQ's own apps: this is the copy bindleUP keeps up to date, and it fits uQ best.".to_string());
            }
            if i.version.is_empty() {
                why.push("Its version isn't known.".to_string());
            } else if versions_differ && compare(&i.version, &newest) == Ordering::Equal {
                score += 3;
                why.push(format!("The newest version ({}).", upstream(&i.version)));
            } else if versions_differ {
                why.push(format!(
                    "An older version ({}, the newest here is {}).",
                    upstream(&i.version),
                    upstream(&newest)
                ));
            } else {
                why.push(format!("The same version as the others ({}).", upstream(&i.version)));
            }
            let (pts, line) = source(&i);
            score += pts;
            why.push(line);
            if sandboxed(i.stack) {
                score += 1;
                why.push("Runs in a sandbox, so it only reaches what it was given.".to_string());
            }
            Copy {
                label: i.stack.label(),
                best: false,
                score,
                why,
                install: i,
            }
        })
        .collect();
    let order = |s: Stack| PREFER.iter().position(|p| *p == s).unwrap_or(PREFER.len());
    copies.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| order(a.install.stack).cmp(&order(b.install.stack)))
            .then_with(|| a.install.id.cmp(&b.install.id))
    });
    if let Some(c) = copies.first_mut() {
        c.best = true;
    }
    let mut ids: Vec<String> = copies.iter().map(|c| c.install.stable_id()).collect();
    ids.sort();
    let name = copies
        .iter()
        .map(|c| c.install.name.as_str())
        .find(|n| !n.is_empty())
        .unwrap_or("An app")
        .to_string();
    Group {
        sig: ids.join("|"),
        name,
        copies,
    }
}
