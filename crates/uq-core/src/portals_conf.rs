//! uQ's portal routing (`packaging/portal/uq-portals.conf`, man portals.conf). The session runs
//! with `XDG_CURRENT_DESKTOP=uQ:Hyprland`, so xdg-desktop-portal looks for `uq-portals.conf`
//! before `hyprland-portals.conf`, but in each folder in turn: a `hyprland-portals.conf` in
//! `~/.config/xdg-desktop-portal` still beats uQ's file in `/usr/share`.
//!
//! Two programs wrote that user file before uQ had its own: `uqportal enable` (its FileChooser
//! and AppChooser lines over a copy of Hyprland's file, with a header line) and noti-fi's
//! `notify portal` (a copy of Hyprland's file with `Notification=gtk`, with a marker line). uQ's
//! file routes the same things, so such a file only hides uQ's later routing. [`migrate`] says
//! what to do with it. Pure: uqd reads and writes the files (`uqd/src/portal_routing.rs`).

/// The first line of a file `uqportal enable` created.
pub const UQPORTAL_MARK: &str = "# Written by uqportal enable.";
/// The first line of a file noti-fi's `notify portal` created.
pub const NOTIFY_MARK: &str = "# managed by notify:";
/// The first line of a user `uq-portals.conf` made from such a file with lines of the person's own.
pub const MOVED_MARK: &str = "# Made by uQ from hyprland-portals.conf: uQ's routing (/usr/share/xdg-desktop-portal/uq-portals.conf) with your own lines from that file at the end.";

const PREFIX: &str = "org.freedesktop.impl.portal.";
/// What `uqportal enable` routes to its backend (uqportal's `conf::interfaces`).
const UQPORTAL_KEYS: [&str; 7] = [
    "FileChooser",
    "AppChooser",
    "Access",
    "Email",
    "Account",
    "DynamicLauncher",
    "Print",
];
/// The `default=` lines the two programs wrote when Hyprland's file was missing.
const FALLBACK_DEFAULTS: [&str; 2] = ["default=hyprland;gtk", "default=*"];

#[derive(Debug, PartialEq, Eq)]
pub enum Migration {
    /// Not written by either program (or nothing to compare with): the person's own file.
    Leave,
    /// Only what the programs wrote: delete it, and uQ's file is used.
    Remove,
    /// Lines of the person's own too: write this as the user `uq-portals.conf` (uQ's routing with
    /// those lines last), then delete the old file.
    Replace(String),
}

fn key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

fn is_section(line: &str) -> bool {
    line.starts_with('[') && line.ends_with(']')
}

/// Whether `line` (trimmed) is one the programs wrote.
fn generated(line: &str, base: &[&str], by_notify: bool) -> bool {
    if line.starts_with(UQPORTAL_MARK) || line.starts_with(NOTIFY_MARK) || is_section(line) {
        return true;
    }
    if base.contains(&line) || FALLBACK_DEFAULTS.contains(&line) {
        return true;
    }
    let Some((key, value)) = key_value(line) else {
        return false;
    };
    let Some(iface) = key.strip_prefix(PREFIX) else {
        return false;
    };
    let first = value.split(';').next().unwrap_or("").trim();
    (UQPORTAL_KEYS.contains(&iface) && first == "uq")
        || (by_notify && iface == "Notification" && value == "gtk")
}

/// What to do with the person's `~/.config/xdg-desktop-portal/hyprland-portals.conf` (`user`),
/// given Hyprland's system copy (`hyprland_base`, what both programs started from) and uQ's
/// (`uq_base`).
pub fn migrate(user: &str, hyprland_base: &str, uq_base: &str) -> Migration {
    let by_uqportal = user.lines().any(|l| l.trim().starts_with(UQPORTAL_MARK));
    let by_notify = user.lines().any(|l| l.trim().starts_with(NOTIFY_MARK));
    if !(by_uqportal || by_notify) || uq_base.trim().is_empty() {
        return Migration::Leave;
    }
    let base: Vec<&str> = hyprland_base
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let own: Vec<&str> = user
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !generated(l, &base, by_notify))
        .collect();
    if !own.iter().any(|l| !l.starts_with('#') && l.contains('=')) {
        return Migration::Remove;
    }
    Migration::Replace(with_own_lines(uq_base, &own))
}

/// `uq_base` with `own` appended to its `[preferred]` group, and the base lines for keys `own`
/// sets taken out (a key twice is ambiguous in a key file).
fn with_own_lines(uq_base: &str, own: &[&str]) -> String {
    let own_keys: Vec<&str> = own
        .iter()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| key_value(l).map(|(k, _)| k))
        .collect();
    let mut lines: Vec<String> = vec![MOVED_MARK.to_string()];
    let mut group = String::new();
    let mut placed = false;
    let place = |lines: &mut Vec<String>| {
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        lines.extend(own.iter().map(|l| l.to_string()));
    };
    for line in uq_base.lines() {
        let t = line.trim();
        if is_section(t) {
            if group == "[preferred]" && !placed {
                place(&mut lines);
                lines.push(String::new());
                placed = true;
            }
            group = t.to_string();
        } else if group == "[preferred]"
            && !t.starts_with('#')
            && key_value(t).is_some_and(|(k, _)| own_keys.contains(&k))
        {
            continue;
        }
        lines.push(line.to_string());
    }
    if !placed {
        if group != "[preferred]" {
            lines.push("[preferred]".into());
        }
        place(&mut lines);
    }
    lines.join("\n") + "\n"
}

/// Whether `xdg_current_desktop` lists uQ, so xdg-desktop-portal reads `uq-portals.conf`.
pub fn lists_uq(xdg_current_desktop: &str) -> bool {
    xdg_current_desktop
        .split(':')
        .any(|d| d.trim().eq_ignore_ascii_case("uq"))
}

#[cfg(test)]
mod tests;
