//! The Appearance page's logic: [`AppearanceState`] talks to uqd (`org.uq.Desktop1`) and is plain
//! Rust, tested against the fake uqd. `crate::appearance_model` is the thin QML object around it.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::{Mutex, Notify};
use uq_core::client::DesktopProxy;

use crate::icon_packs;
use crate::pages::restore::bindle::{self, Run};
use crate::pages::runner::{ORIGIN, PageLogic, parse_json, patch_section, sources};
use crate::system_lists;

/// The `appearance` section's fields that [`Op::SetField`] may change: all of them.
const FIELDS: [&str; 14] = uq_core::settings::Appearance::FIELDS;

/// What the page asks for.
#[derive(Debug, Clone)]
pub enum Op {
    /// Just read everything.
    Refresh,
    SetTheme {
        id: String,
        variant: String,
    },
    SetSchedule(String),
    /// Replace one field of the `appearance` section (`null` = use the theme).
    SetField {
        field: String,
        value: Value,
    },
    /// Install an icon pack of the gallery with Bindle; its output shows as `packRun`.
    InstallPack(String),
}

pub struct AppearanceState {
    conn: zbus::Connection,
    /// Writes read-modify-write the section, so one at a time.
    write: Mutex<()>,
    icon_dirs: Vec<PathBuf>,
    /// The `bindle` that installs icon packs; `None` when Bindle isn't installed.
    bindle: Option<PathBuf>,
    /// The icon pack being installed, or the last one.
    pub run: Arc<Run>,
}

impl AppearanceState {
    pub fn new(conn: zbus::Connection, icon_dirs: Vec<PathBuf>) -> Self {
        Self::with_bindle(conn, icon_dirs, bindle::find())
    }

    pub fn with_bindle(
        conn: zbus::Connection,
        icon_dirs: Vec<PathBuf>,
        bindle: Option<PathBuf>,
    ) -> Self {
        Self {
            conn,
            write: Mutex::new(()),
            icon_dirs,
            bindle,
            run: Arc::new(Run::default()),
        }
    }

    /// Start Bindle on the pack; the page follows its lines through `watch`.
    fn install_pack(&self, id: &str) -> zbus::Result<()> {
        let failure = |m: &str| zbus::Error::Failure(m.into());
        let pack = icon_packs::find(id).ok_or_else(|| failure("there is no such icon pack"))?;
        let exe = self
            .bindle
            .as_deref()
            .ok_or_else(|| failure("Bindle isn't installed, and it installs icon packs"))?;
        self.run
            .start(exe, icon_packs::install_args(pack), pack.id)
            .map_err(|e| failure(&e))
    }
}

/// `[{id, name, user}]` from `ListThemeInfo`; when uqd can't answer that (an older one), the ids
/// from `ListThemes`, each named by its id.
async fn theme_list(proxy: &DesktopProxy<'_>) -> zbus::Result<Value> {
    if let Ok(text) = proxy.list_theme_info().await
        && let Ok(info) = parse_json(&text)
        && let Some(list) = info["themes"].as_array()
    {
        let themes: Vec<Value> = list
            .iter()
            .map(|t| json!({"id": t["id"], "name": t["name"], "user": t["user"] == true}))
            .collect();
        return Ok(Value::Array(themes));
    }
    let ids = proxy.list_themes().await?;
    Ok(Value::Array(
        ids.into_iter()
            .map(|id| json!({"id": id, "name": id, "user": false}))
            .collect(),
    ))
}

/// The state is `{themes: [{id, name, user}], theme, variant, schedule, appearance, cursorThemes, iconThemes,
/// sources, iconPacks, packRun, bindle}` (`iconPacks`: see [`icon_packs::gallery`]).
impl PageLogic for AppearanceState {
    type Op = Op;

    fn refresh() -> Op {
        Op::Refresh
    }

    fn is_refresh(op: &Op) -> bool {
        matches!(op, Op::Refresh)
    }

    fn write_lock(&self) -> &Mutex<()> {
        &self.write
    }

    async fn apply(&self, op: Op) -> zbus::Result<()> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        match op {
            Op::Refresh => Ok(()),
            Op::SetTheme { id, variant } => proxy.set_theme(&id, &variant, ORIGIN).await,
            Op::SetSchedule(schedule) => proxy.set_schedule(&schedule, ORIGIN).await,
            Op::SetField { field, value } => {
                if !FIELDS.contains(&field.as_str()) {
                    return Err(zbus::Error::Failure(format!("unknown field {field:?}")));
                }
                patch_section(&proxy, "appearance", |section| {
                    section.insert(field, value);
                    Ok(())
                })
                .await
            }
            Op::InstallPack(id) => self.install_pack(&id),
        }
    }

    async fn snapshot(&self) -> zbus::Result<Value> {
        let proxy = DesktopProxy::new(&self.conn).await?;
        let (theme, variant) = proxy.get_theme().await?;
        let themes = theme_list(&proxy).await?;
        let schedule = parse_json(&proxy.get_schedule().await?)?;
        let appearance = parse_json(&proxy.get_section("appearance").await?)?;
        let sources = sources(&proxy, &["appearance"]).await;
        let dark = variant == "dark";
        Ok(json!({
            "themes": themes,
            "theme": theme,
            "variant": variant,
            "schedule": schedule,
            "appearance": appearance,
            "cursorThemes": system_lists::cursor_themes(&self.icon_dirs),
            "iconThemes": system_lists::icon_themes(&self.icon_dirs),
            "sources": sources,
            "iconPacks": icon_packs::gallery(&self.icon_dirs, &theme, dark),
            "packRun": self.run.get(),
            "bindle": self.bindle.is_some(),
        }))
    }

    async fn watch(&self, changed: Arc<Notify>) {
        loop {
            self.run.changed.notified().await;
            changed.notify_one();
        }
    }
}

#[cfg(test)]
mod pack_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::fake_uqd::{self, Rig};
    use crate::pages::runner::{Outcome, run};
    use uq_core::state::State;
    use uq_core::test_bus::{connect, private_bus};

    async fn rig() -> (Rig, AppearanceState) {
        let mut state = State {
            theme: "gruvbox".into(),
            ..State::default()
        };
        state
            .settings
            .set_section(
                "appearance",
                json!({"ui_font": "Inter", "font_size": 11, "qt_style": "fusion"}),
            )
            .unwrap();
        let r = fake_uqd::rig(state).await;
        let page = AppearanceState::new(r.client.clone(), vec![]);
        (r, page)
    }

    fn section(r: &Rig) -> Value {
        r.state
            .lock()
            .unwrap()
            .settings
            .section("appearance")
            .unwrap()
    }

    fn field(field: &str, value: Value) -> Op {
        Op::SetField {
            field: field.into(),
            value,
        }
    }

    #[tokio::test]
    async fn set_field_keeps_other_fields() {
        let (r, page) = rig().await;
        let out = run(&page, field("mono_font", json!("JetBrains Mono"))).await;
        assert_eq!(out.error, None);
        let a = &out.state["appearance"];
        assert_eq!(a["mono_font"], "JetBrains Mono");
        assert_eq!(a["ui_font"], "Inter");
        assert_eq!(a["font_size"], 11);
        assert_eq!(a["qt_style"], "fusion");
        assert_eq!(section(&r), *a);

        // "Use theme": null clears one override and leaves the rest.
        let out = run(&page, field("ui_font", Value::Null)).await;
        assert_eq!(out.state["appearance"]["ui_font"], Value::Null);
        assert_eq!(out.state["appearance"]["mono_font"], "JetBrains Mono");

        let out = run(
            &page,
            Op::SetTheme {
                id: "dracula".into(),
                variant: "light".into(),
            },
        )
        .await;
        assert_eq!(
            (&out.state["theme"], &out.state["variant"]),
            (&json!("dracula"), &json!("light"))
        );
        assert_eq!(out.state["themes"][0]["id"], "dracula");
        assert_eq!(out.state["schedule"]["mode"], "off");
    }

    #[tokio::test]
    async fn themes_carry_names_and_user_flag() {
        let (r, page) = rig().await;
        let text = r
            .themes
            .text_of("gruvbox")
            .unwrap()
            .replacen("id = \"gruvbox\"", "id = \"ocean\"", 1)
            .replacen("name = \"Gruvbox\"", "name = \"Ocean\"", 1);
        r.themes.add(&text);
        let out = run(&page, Op::Refresh).await;
        assert_eq!(
            out.state["themes"],
            json!([
                {"id": "dracula", "name": "Dracula", "user": false},
                {"id": "gruvbox", "name": "Gruvbox", "user": false},
                {"id": "user-ocean", "name": "Ocean", "user": true},
            ])
        );
    }

    #[tokio::test]
    async fn concurrent_field_changes_both_land() {
        let (r, page) = rig().await;
        let (a, b) = tokio::join!(
            run(&page, field("mono_font", json!("Fira Code"))),
            run(&page, field("cursor_size", json!(32)))
        );
        assert_eq!((a.error, b.error), (None, None));
        let section = section(&r);
        assert_eq!(section["mono_font"], "Fira Code");
        assert_eq!(section["cursor_size"], 32);
        assert_eq!(section["ui_font"], "Inter");
    }

    #[tokio::test]
    async fn error_restores_state() {
        let (_r, page) = rig().await;
        let before = run(&page, Op::Refresh).await.state;
        let out = run(&page, field("font_size", json!(99))).await;
        let error = out.error.unwrap();
        assert!(error.contains("font_size"), "{error}");
        assert_eq!(
            out.state, before,
            "the controls get the last good values back"
        );
        assert_eq!(out.state["appearance"]["font_size"], 11);

        let out = run(&page, field("nope", json!(1))).await;
        assert!(out.error.unwrap().contains("unknown field"));
    }

    #[tokio::test]
    async fn snapshot_includes_appearance_sources() {
        let (r, page) = rig().await;
        r.explain
            .set("appearance.cursor_size", json!({"source": "runtime"}));
        let out = run(&page, Op::Refresh).await;
        let s = &out.state["sources"];
        assert_eq!(s["ui-font"], json!({"source": "uq", "detail": null}));
        assert_eq!(s["mono-font"], json!({"source": "theme", "detail": null}));
        assert_eq!(
            s["cursor-size"],
            json!({"source": "runtime", "detail": null})
        );
        assert!(s.get("gaps-inner").is_none(), "{s}");
    }

    #[tokio::test]
    async fn uqd_down_gives_empty_state_without_an_error() {
        let bus = private_bus();
        let page = AppearanceState::new(connect(&bus).await, vec![]);
        let out = run(&page, Op::Refresh).await;
        assert_eq!(
            out,
            Outcome {
                state: json!({}),
                error: None
            }
        );
    }

    /// Every field the page writes keeps its value: a fresh page object on the same uqd reads
    /// back what each `Op` wrote, so no control resets itself.
    #[tokio::test]
    async fn every_field_round_trips() {
        let (r, page) = rig().await;
        let mut writes = vec![
            (
                Op::SetTheme {
                    id: "dracula".into(),
                    variant: "light".into(),
                },
                "/theme",
                json!("dracula"),
            ),
            (
                Op::SetTheme {
                    id: "dracula".into(),
                    variant: "light".into(),
                },
                "/variant",
                json!("light"),
            ),
            (
                Op::SetSchedule(
                    r#"{"mode":"fixed","light_at":"07:00:00","dark_at":"19:30:00"}"#.into(),
                ),
                "/schedule/mode",
                json!("fixed"),
            ),
        ];
        for (name, value) in [
            ("ui_font", json!("Noto Sans")),
            ("mono_font", json!("JetBrains Mono")),
            ("font_size", json!(14)),
            ("cursor_theme", json!("Adwaita")),
            ("cursor_size", json!(32)),
            ("icon_theme", json!("Papirus")),
            ("qt_style", json!("uq")),
            ("theme_apps", json!(false)),
            ("accent", json!("#3584e4")),
            ("day_theme", json!("matcha")),
            ("night_theme", json!("dracula")),
            ("font_antialias", json!(false)),
            ("font_hinting", json!("full")),
            ("font_subpixel", json!("rgb")),
        ] {
            writes.push((
                field(name, value.clone()),
                Box::leak(format!("/appearance/{name}").into_boxed_str()),
                value,
            ));
        }
        assert_eq!(
            writes.len() - 3,
            FIELDS.len(),
            "a field was added without a round trip"
        );

        let before = run(&page, Op::Refresh).await.state;
        for (op, pointer, want) in &writes {
            assert_ne!(
                before.pointer(pointer),
                Some(want),
                "{pointer} starts at the value"
            );
            let out = run(&page, op.clone()).await;
            assert_eq!(out.error, None, "{pointer}");
        }
        let fresh = AppearanceState::new(r.client.clone(), vec![]);
        let state = run(&fresh, Op::Refresh).await.state;
        for (_, pointer, want) in &writes {
            assert_eq!(state.pointer(pointer), Some(want), "{pointer} reads back");
        }
    }
}
