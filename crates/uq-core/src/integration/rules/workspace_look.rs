//! Optional `[window_rule.workspace_look]`: layout, gaps and animations for the rule's
//! workspace, derived at render time (Phase 4 §3.3 game-workspace extras). Never written into
//! the person's `layouts` or `rules`.

use super::{AppRule, RULE_NAME_PREFIX};
use crate::lua::{Layout, workspace_selector};
use crate::rules::{WindowEffects, WindowMatch, WindowRule, WorkspaceRule};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::str::FromStr;

/// What a packaged rule may ask of its workspace when turned on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkspaceLook {
    /// One of [`Layout::ALL`]; missing means master at render.
    pub layout: Option<Layout>,
    /// Gaps in and out (0–100); missing means 0 at render.
    pub gaps: Option<u32>,
    /// `false` (or missing) turns animations off on that workspace; `true` leaves them alone.
    pub animations: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawWorkspaceLook {
    layout: Option<String>,
    gaps: Option<i64>,
    animations: Option<bool>,
}

/// Parse and validate a `[window_rule.workspace_look]` table.
pub(super) fn from_raw(raw: RawWorkspaceLook, at: &str) -> Result<WorkspaceLook, String> {
    let layout = match raw.layout {
        None => None,
        Some(s) => Some(
            Layout::from_str(&s)
                .map_err(|_| format!("{at}: layout must be {}, not {s:?}", Layout::NAMES))?,
        ),
    };
    let gaps = match raw.gaps {
        None => None,
        Some(n) if (0..=100).contains(&n) => Some(n as u32),
        Some(n) => {
            return Err(format!("{at}: gaps must be 0 to 100, not {n}"));
        }
    };
    Ok(WorkspaceLook {
        layout,
        gaps,
        animations: raw.animations,
    })
}

/// Plain lines for Settings, using the same defaults render applies.
pub fn look_text(look: &WorkspaceLook) -> Vec<String> {
    let mut o = Vec::new();
    let layout = look.layout.unwrap_or(Layout::Master);
    o.push(format!("{} layout", layout.as_str()));
    match look.gaps.unwrap_or(0) {
        0 => o.push("No gaps".into()),
        g => {
            o.push(format!("Gap between windows: {g}"));
            o.push(format!("Gap at the screen edge: {g}"));
        }
    }
    if !look.animations.unwrap_or(false) {
        o.push("No animations".into());
    }
    o
}

#[derive(Debug, Clone, Copy)]
struct Resolved {
    layout: Layout,
    gaps: u32,
    no_anim: bool,
}

fn resolve(look: &WorkspaceLook) -> Resolved {
    Resolved {
        layout: look.layout.unwrap_or(Layout::Master),
        gaps: look.gaps.unwrap_or(0),
        no_anim: !look.animations.unwrap_or(false),
    }
}

/// Person already owns this selector in `layouts` or `rules.workspace`.
fn person_owns(sel: &str, layouts: &BTreeMap<String, Layout>, workspace: &[WorkspaceRule]) -> bool {
    layouts.contains_key(sel)
        || workspace
            .iter()
            .any(|r| workspace_selector(&r.workspace) == sel)
}

/// Layout, workspace gaps and no-anim window rules from enabled app rules that declare
/// `workspace_look`, combined by workspace selector. Selectors the person already has in
/// `layouts` or `rules.workspace` are skipped. Two looks on the same selector share one
/// workspace line (first layout/gaps win; any `animations = false` keeps no-anim).
pub fn derive(
    apps: &[AppRule],
    person_layouts: &BTreeMap<String, Layout>,
    person_workspace: &[WorkspaceRule],
) -> (
    BTreeMap<String, Layout>,
    Vec<WorkspaceRule>,
    Vec<WindowRule>,
) {
    let mut by_sel: BTreeMap<String, Resolved> = BTreeMap::new();
    for app in apps {
        let (Some(ws), Some(look)) = (&app.workspace, &app.workspace_look) else {
            continue;
        };
        let sel = workspace_selector(ws);
        if person_owns(&sel, person_layouts, person_workspace) {
            continue;
        }
        let got = resolve(look);
        match by_sel.get_mut(&sel) {
            Some(have) => {
                if got.no_anim {
                    have.no_anim = true;
                }
            }
            None => {
                by_sel.insert(sel, got);
            }
        }
    }
    let mut layouts = BTreeMap::new();
    let mut workspace = Vec::new();
    let mut no_anim = Vec::new();
    for (sel, look) in by_sel {
        layouts.insert(sel.clone(), look.layout);
        workspace.push(WorkspaceRule {
            workspace: sel.clone(),
            monitor: None,
            default: None,
            persistent: None,
            gaps_in: Some(look.gaps),
            gaps_out: Some(look.gaps),
            border_size: None,
        });
        if look.no_anim {
            let id = format!("{RULE_NAME_PREFIX}look.{}", sel.replace([':', ' '], "."));
            no_anim.push(WindowRule {
                name: id.clone(),
                id,
                enabled: true,
                matches: WindowMatch {
                    workspace: Some(sel),
                    ..WindowMatch::default()
                },
                effects: WindowEffects {
                    no_anim: Some(true),
                    ..WindowEffects::default()
                },
            });
        }
    }
    (layouts, workspace, no_anim)
}

/// Window rules for the enabled apps, plus derived no-anim rules, with the derived workspace
/// rules and layouts for the Rules from apps block.
pub fn extras_for(
    apps: &[AppRule],
    person_layouts: &BTreeMap<String, Layout>,
    person_workspace: &[WorkspaceRule],
) -> (
    Vec<WindowRule>,
    Vec<WorkspaceRule>,
    BTreeMap<String, Layout>,
) {
    let (layouts, workspace, no_anim) = derive(apps, person_layouts, person_workspace);
    let mut window: Vec<WindowRule> = apps.iter().flat_map(AppRule::window_rules).collect();
    window.extend(no_anim);
    (window, workspace, layouts)
}
