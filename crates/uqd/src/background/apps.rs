//! Which apps have windows, by app id: pure, over Hyprland's client list and each window's
//! process cgroup.

use serde::Deserialize;
use std::collections::HashMap;

/// The parts of a `hyprctl -j clients` entry used here.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Client {
    #[serde(default)]
    pub pid: i32,
    #[serde(default)]
    pub class: String,
    /// 0 for the focused window.
    #[serde(default = "unfocused", rename = "focusHistoryID")]
    pub focus_history_id: i64,
}

fn unfocused() -> i64 {
    -1
}

/// The most windows looked at.
const MAX_CLIENTS: usize = 512;
const MAX_ID_CHARS: usize = 255;

/// `None` when the text isn't Hyprland's client list.
pub fn parse_clients(json: &str) -> Option<Vec<Client>> {
    let mut v: Vec<Client> = serde_json::from_str(json).ok()?;
    v.truncate(MAX_CLIENTS);
    Some(v)
}

/// A plausible app id: reverse-DNS-ish letters, digits, `.`, `_` and `-`.
fn plausible(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_CHARS
        && !id.starts_with(['.', '-'])
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The app id in a process's cgroup: a Flatpak's `app-flatpak-<id>-<n>.scope`, or a systemd
/// app scope or service named the XDG way (`app-<launcher>-<id>-<n>.scope`,
/// `app-<id>@<n>.service`). `None` when the process isn't in one.
pub fn cgroup_app_id(cgroup: &str) -> Option<String> {
    let leaf = cgroup.lines().find_map(|l| l.strip_prefix("0::"))?;
    let unit = leaf.rsplit('/').find(|p| p.starts_with("app-"))?;
    let unit = unit.strip_prefix("app-")?;
    if let Some(rest) = unit.strip_prefix("flatpak-") {
        let scope = rest.strip_suffix(".scope")?;
        let (id, _) = scope.rsplit_once('-')?;
        return plausible(id).then(|| id.to_string());
    }
    if let Some((id, _)) = unit.split_once('@') {
        return (id.contains('.') && plausible(id)).then(|| id.to_string());
    }
    // `app-<launcher>-<id>-<random>.scope`: the id is the part with dots.
    let scope = unit.strip_suffix(".scope")?;
    let (head, _) = scope.rsplit_once('-')?;
    let id = head.split_once('-').map_or(head, |(_, id)| id);
    (id.contains('.') && plausible(id)).then(|| id.to_string())
}

/// Each app with a window, by app id: 1 (a window open) or 2 (the focused window). An app is
/// listed by its window class and, when its process runs in an app cgroup, by that id too, so
/// a Flatpak whose class differs from its id is still seen.
pub fn app_states(
    clients: &[Client],
    cgroup: &dyn Fn(i32) -> Option<String>,
) -> HashMap<String, u32> {
    let mut out: HashMap<String, u32> = HashMap::new();
    for c in clients {
        let state = if c.focus_history_id == 0 { 2 } else { 1 };
        let from_cgroup = (c.pid > 0)
            .then(|| cgroup(c.pid))
            .flatten()
            .and_then(|t| cgroup_app_id(&t));
        let ids = [Some(c.class.clone()).filter(|c| plausible(c)), from_cgroup];
        for id in ids.into_iter().flatten() {
            let e = out.entry(id).or_insert(0);
            *e = (*e).max(state);
        }
    }
    out
}
