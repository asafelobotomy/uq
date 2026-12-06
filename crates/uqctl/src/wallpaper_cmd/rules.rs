//! `uqctl wallpaper collection`, `rules` and `preset`: uQ's own wallpapers and the rules that
//! swap the picture. The presets come from `uq_core::wallpaper_pack`, the same as Settings'.

use super::UNDERSTAND;
use serde_json::{Map, Value, json};
use std::path::Path;
use uq_core::wallpaper_pack::{self, PRESETS};

pub const PRESET_NAMES: [&str; 5] = [
    PRESETS[0].0,
    PRESETS[1].0,
    PRESETS[2].0,
    PRESETS[3].0,
    "none",
];

const NOT_INSTALLED: &str =
    "uQ's wallpaper collection isn't installed. Install the uq-wallpapers package to get it.";

/// One line per collection (its folder and how many pictures), then one per picture.
pub fn collection(base: &Path) -> Result<Vec<String>, String> {
    let m = wallpaper_pack::load(base).ok_or(NOT_INSTALLED)?;
    let mut out: Vec<String> = m
        .collections
        .iter()
        .map(|c| {
            let n = m
                .pictures
                .iter()
                .filter(|p| p.collections.contains(&c.id))
                .count();
            format!("{}\t{}\t{n} pictures\t{}", c.id, c.name, c.folder)
        })
        .collect();
    out.push(String::new());
    out.extend(m.pictures.iter().map(|p| {
        format!(
            "{}\t{} by {} ({})\t{}",
            p.id, p.title, p.author, p.license, p.file
        )
    }));
    Ok(out)
}

/// One line per rule: display, place, when, what it shows.
pub fn list(section: &Value) -> Result<Vec<String>, String> {
    let outputs = section
        .get("outputs")
        .and_then(Value::as_object)
        .ok_or(UNDERSTAND)?;
    let mut out = Vec::new();
    for (name, e) in outputs {
        let shown = if name == super::ALL {
            "every display"
        } else {
            name
        };
        for (i, r) in e
            .get("rules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            out.push(format!("{shown}\t{}\t{}\t{}", i + 1, when(r), what(r)));
        }
    }
    if out.is_empty() {
        out.push("No rules: each display shows its own picture or slideshow.".into());
    }
    Ok(out)
}

fn when(r: &Value) -> String {
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    let mut parts = Vec::new();
    if let Some(n) = s("name") {
        parts.push(format!("{n}:"));
    }
    if let (Some(a), Some(b)) = (s("date_from"), s("date_to")) {
        parts.push(format!("{a} to {b}"));
    }
    if let Some(days) = r.get("days").and_then(Value::as_array) {
        const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let d: Vec<&str> = days
            .iter()
            .filter_map(|d| d.as_u64())
            .filter_map(|d| NAMES.get(d.wrapping_sub(1) as usize).copied())
            .collect();
        parts.push(d.join(","));
    }
    if let (Some(a), Some(b)) = (s("time_from"), s("time_to")) {
        parts.push(format!("{a}-{b}"));
    }
    if let Some(st) = s("state") {
        parts.push(format!("while {st}"));
    }
    parts.join(" ")
}

fn what(r: &Value) -> String {
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    s("folder")
        .map(|f| format!("{f}/ (slideshow)"))
        .or_else(|| s("image").map(str::to_owned))
        .unwrap_or_default()
}

/// The section with `output`'s rules replaced by preset `name` (`none`: no rules). A display
/// without an entry gets one starting from the shared one, so it keeps its picture.
pub fn with_preset(
    section: &Value,
    name: &str,
    output: &str,
    base: &Path,
) -> Result<Value, String> {
    let rules = if name == "none" {
        Vec::new()
    } else {
        wallpaper_pack::load(base).ok_or(NOT_INSTALLED)?;
        wallpaper_pack::preset(name, base).ok_or_else(|| format!("There's no preset {name:?}."))?
    };
    let mut next = section.clone();
    let root = next.as_object_mut().ok_or(UNDERSTAND)?;
    let outputs = root
        .entry("outputs")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or(UNDERSTAND)?;
    let shared = outputs
        .get(super::ALL)
        .cloned()
        .unwrap_or_else(|| json!({}));
    let entry = outputs
        .entry(output)
        .or_insert(shared)
        .as_object_mut()
        .ok_or(UNDERSTAND)?;
    if rules.is_empty() {
        entry.remove("rules");
    } else {
        entry.insert(
            "rules".into(),
            serde_json::to_value(rules).map_err(|e| e.to_string())?,
        );
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("collection.json"),
            json!({"version": 1, "collections": [{"id": "night", "name": "Night"}],
                   "pictures": [{"id": "a", "title": "A", "author": "X",
                                 "source": "https://e/a", "license": "CC0 1.0",
                                 "file": "all/a.jpg", "thumb": "thumbs/a.jpg",
                                 "collections": ["night"]}]})
            .to_string(),
        )
        .unwrap();
        d
    }

    #[test]
    fn presets_replace_rules_and_none_clears_them() {
        let d = pack();
        let s = json!({"outputs": {"*": {"image": "/a.png", "rules": [{"state": "dnd", "image": "/b.png"}]}}});
        let n = with_preset(&s, "light-dark", "*", d.path()).unwrap();
        let rules = n["outputs"]["*"]["rules"].as_array().unwrap();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0]["state"], "dark");
        assert_eq!(n["outputs"]["*"]["image"], "/a.png");
        let n = with_preset(&n, "none", "*", d.path()).unwrap();
        assert_eq!(n, json!({"outputs": {"*": {"image": "/a.png"}}}));
        // A display without its own entry starts from the shared one.
        let n = with_preset(&s, "time-of-day", "DP-1", d.path()).unwrap();
        assert_eq!(n["outputs"]["DP-1"]["image"], "/a.png");
        assert_eq!(n["outputs"]["DP-1"]["rules"].as_array().unwrap().len(), 4);
        assert!(with_preset(&s, "seasons", "*", &d.path().join("gone")).is_err());
    }

    #[test]
    fn lists_rules_and_the_collection() {
        let s = json!({"outputs": {"*": {"rules": [
            {"name": "Nights", "time_from": "21:00", "time_to": "06:00", "folder": "/n"},
            {"days": [6, 7], "state": "plugged", "image": "/w.jpg"}]}}});
        assert_eq!(
            list(&s).unwrap(),
            vec![
                "every display\t1\tNights: 21:00-06:00\t/n/ (slideshow)",
                "every display\t2\tSat,Sun while plugged\t/w.jpg"
            ]
        );
        assert_eq!(list(&json!({"outputs": {}})).unwrap().len(), 1);
        let d = pack();
        let lines = collection(d.path()).unwrap();
        assert!(
            lines[0].starts_with("night\tNight\t1 pictures\t"),
            "{lines:?}"
        );
        assert!(lines[2].starts_with("a\tA by X (CC0 1.0)\t"), "{lines:?}");
        assert!(collection(&d.path().join("gone")).is_err());
    }
}
