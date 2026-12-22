//! `uqctl sets`: app sets, the open apps kept under a name and opened again on their workspaces.

use clap::Subcommand;
use serde_json::Value;
use uq_core::settings::clean_text_spaced;

use crate::profile_cmd::describe;

#[derive(Subcommand, Debug, PartialEq)]
pub enum SetsCmd {
    /// List your sets and the apps in each.
    List,
    /// Keep the apps that are open now, with their workspaces, as NAME.
    Save { name: String },
    /// Open a set's apps; the ones that are open already are left as they are.
    Open { name: String },
    /// Remove a set. Its apps stay as they are.
    Remove { name: String },
}

/// `Work: Firefox (1), kyko (2)`.
fn lines(json: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let text = |v: &Value| clean_text_spaced(v.as_str().unwrap_or(""), 80);
    let all = v.as_array().map_or(&[][..], Vec::as_slice).iter();
    all.map(|s| {
        let apps = s["apps"].as_array().map_or(&[][..], Vec::as_slice).iter();
        let apps = apps.map(|a| format!("{} ({})", text(&a["name"]), a["workspace"]));
        format!(
            "{}: {}",
            text(&s["name"]),
            apps.collect::<Vec<_>>().join(", ")
        )
    })
    .collect()
}

pub async fn run(proxy: &zbus::Proxy<'_>, cmd: SetsCmd) -> Result<Vec<String>, String> {
    let (what, name) = match cmd {
        SetsCmd::List => ("list", String::new()),
        SetsCmd::Save { name } => ("save", name),
        SetsCmd::Open { name } => ("open", name),
        SetsCmd::Remove { name } => ("remove", name),
    };
    let json: String = proxy
        .call("AppSets", &(what, name))
        .await
        .map_err(describe)?;
    if what == "open" {
        return Ok(Vec::new());
    }
    let all = lines(&json);
    if all.is_empty() {
        return Ok(vec![
            "No app sets yet. Keep the open apps as one: uqctl sets save NAME".into(),
        ]);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_line_names_the_apps_and_workspaces() {
        let json = r#"[{"name":"Work","apps":[{"id":"a.desktop","name":"Firefox","workspace":1},{"id":"b.desktop","name":"kyko","workspace":2}]}]"#;
        assert_eq!(super::lines(json), ["Work: Firefox (1), kyko (2)"]);
        assert!(super::lines("oops").is_empty());
    }
}
