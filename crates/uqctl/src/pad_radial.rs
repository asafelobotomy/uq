//! `uqctl pad radial`: what is on uqRadial, the ring of shortcuts a controller's left-stick
//! click (or SUPER+`) opens. The ring lives in `uqpad.toml` as `radial = [...]`.

use clap::Subcommand;
use uqpad::config::Config;
use uqpad::radial::{self, MAX_ITEMS};

#[derive(Subcommand)]
pub enum RadialCmd {
    /// The ring from the top round clockwise, and every built-in action that can go on it.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Put an item on the ring: a built-in action's id (see `list`), app:<desktop id> or
    /// cmd:<command line>. At the end, or at --at N (1 is the top).
    Add {
        item: String,
        #[arg(long)]
        at: Option<usize>,
    },
    Remove {
        item: String,
    },
    /// Move an item to place N (1 is the top).
    Move {
        item: String,
        to: usize,
    },
    /// Back to the ring uQ starts with.
    Reset,
}

fn place(ring: &[String], item: &str) -> Result<usize, String> {
    ring.iter()
        .position(|i| i == item)
        .ok_or_else(|| format!("{item} is not on the ring"))
}

/// Apply one change to the ring. Pure, so the rules are tested without a file. `List` changes
/// nothing.
pub fn apply(cfg: &mut Config, cmd: &RadialCmd) -> Result<(), String> {
    let ring = &mut cfg.radial;
    match cmd {
        RadialCmd::List { .. } => {}
        RadialCmd::Add { item, at } => {
            let item = item.trim();
            radial::check(item)?;
            if ring.iter().any(|i| i == item) {
                return Err(format!("{item} is already on the ring"));
            }
            if ring.len() >= MAX_ITEMS {
                return Err(format!(
                    "the ring holds {MAX_ITEMS} at most: remove one first"
                ));
            }
            let at = at.map_or(ring.len(), |n| n.clamp(1, ring.len() + 1) - 1);
            ring.insert(at, item.to_string());
        }
        RadialCmd::Remove { item } => {
            let at = place(ring, item.trim())?;
            ring.remove(at);
        }
        RadialCmd::Move { item, to } => {
            let from = place(ring, item.trim())?;
            let it = ring.remove(from);
            let to = (*to).clamp(1, ring.len() + 1) - 1;
            ring.insert(to, it);
        }
        RadialCmd::Reset => *ring = radial::default_ring(),
    }
    Ok(())
}

/// The apps that can be pinned: every app the launcher shows, by name, once each (the first
/// folder that has an id wins, as for launching).
pub fn apps() -> Vec<serde_json::Value> {
    use uq_core::desktop_entry::{UQ_DESKTOPS, get_key, read_entry, shows_in};
    let mut seen = std::collections::BTreeSet::new();
    let mut out: Vec<(String, serde_json::Value)> = Vec::new();
    for dir in uq_core::paths::Paths::from_env().startup.app_dirs() {
        let Ok(list) = std::fs::read_dir(&dir) else {
            continue;
        };
        for f in list.flatten() {
            let file = f.file_name().to_string_lossy().into_owned();
            if !file.ends_with(".desktop") || !seen.insert(file.clone()) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(f.path()) else {
                continue;
            };
            let e = read_entry(&text);
            let hidden =
                e.hidden || get_key(&text, "Desktop Entry", "NoDisplay").as_deref() == Some("true");
            let id = format!("app:{file}");
            if hidden
                || e.kind.as_deref() != Some("Application")
                || !shows_in(&e, &UQ_DESKTOPS)
                || radial::check(&id).is_err()
            {
                continue;
            }
            let name = e
                .name
                .unwrap_or_else(|| file.trim_end_matches(".desktop").to_string());
            let icon = e.icon.unwrap_or_default();
            out.push((
                name.to_lowercase(),
                serde_json::json!({"id": id, "label": name, "icon": icon}),
            ));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|(_, v)| v).collect()
}

/// The ring, the catalogue and the apps, as Settings reads them. Apps on the ring get their
/// names here too (the shell fills them in itself).
pub fn listing(cfg: &Config, apps: &[serde_json::Value]) -> serde_json::Value {
    let mut ring = radial::items(&cfg.radial);
    for it in ring.iter_mut() {
        if it["kind"] == "app"
            && let Some(a) = apps.iter().find(|a| a["id"] == it["id"])
        {
            it["label"] = a["label"].clone();
            it["icon"] = a["icon"].clone();
        }
    }
    serde_json::json!({
        "ring": ring,
        "actions": radial::catalogue(),
        "apps": apps,
        "max": MAX_ITEMS,
    })
}

/// The ring as people read it.
pub fn describe(cfg: &Config) -> String {
    let mut out = String::from("On the ring, from the top round clockwise:\n");
    for (n, it) in radial::items(&cfg.radial).iter().enumerate() {
        let label = it["label"].as_str().filter(|l| !l.is_empty());
        let id = it["id"].as_str().unwrap_or("");
        out.push_str(&format!("  {:>2}. {}\n", n + 1, label.unwrap_or(id)));
    }
    out.push_str("\nBuilt-in actions (uqctl pad radial add ID):\n");
    for b in radial::BUILTINS.iter() {
        out.push_str(&format!("  {:<18} {}\n", b.id, b.label));
    }
    out.push_str("  app:<desktop id>   an app\n  cmd:<command line> a command of your own\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(cfg: &mut Config, item: &str, at: Option<usize>) -> Result<(), String> {
        apply(
            cfg,
            &RadialCmd::Add {
                item: item.into(),
                at,
            },
        )
    }

    #[test]
    fn items_are_checked_placed_and_held_once() {
        let mut cfg = Config::default();
        assert_eq!(cfg.radial.len(), 8);
        add(&mut cfg, "app:org.kde.dolphin.desktop", Some(1)).unwrap();
        assert_eq!(cfg.radial[0], "app:org.kde.dolphin.desktop");
        assert!(add(&mut cfg, "appmenu", None).is_err(), "already there");
        assert!(add(&mut cfg, "fly", None).is_err());
        add(&mut cfg, "cmd:kyko --hold", None).unwrap();
        assert_eq!(cfg.radial.last().unwrap(), "cmd:kyko --hold");
        add(&mut cfg, "close", None).unwrap();
        add(&mut cfg, "float", None).unwrap();
        assert_eq!(cfg.radial.len(), MAX_ITEMS);
        assert!(add(&mut cfg, "mute", None).is_err(), "full");

        apply(
            &mut cfg,
            &RadialCmd::Move {
                item: "float".into(),
                to: 2,
            },
        )
        .unwrap();
        assert_eq!(cfg.radial[1], "float");
        apply(
            &mut cfg,
            &RadialCmd::Remove {
                item: "float".into(),
            },
        )
        .unwrap();
        assert!(!cfg.radial.contains(&"float".to_string()));
        assert!(
            apply(
                &mut cfg,
                &RadialCmd::Remove {
                    item: "float".into()
                }
            )
            .is_err()
        );
        apply(&mut cfg, &RadialCmd::Reset).unwrap();
        assert_eq!(cfg.radial, radial::default_ring());
    }

    #[test]
    fn the_listing_has_the_ring_and_every_action() {
        let cfg = Config::default();
        let apps = vec![serde_json::json!({"id": "app:x.desktop", "label": "X", "icon": "x"})];
        let mut cfg = cfg;
        cfg.radial.push("app:x.desktop".into());
        let l = listing(&cfg, &apps);
        assert_eq!(l["ring"].as_array().unwrap().len(), 9);
        assert_eq!(l["ring"][8]["label"], "X");
        assert_eq!(
            l["actions"].as_array().unwrap().len(),
            radial::BUILTINS.len()
        );
        assert!(describe(&cfg).contains("1. App menu"));
    }
}
