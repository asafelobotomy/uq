//! Reset, backup and restore points cover every setting: each switch and number of every
//! settings section is changed through a real uqd, then a reset must put all of them back to
//! the defaults, and a backup file and a restore point must each bring all of them back. A
//! section or key added later is covered without touching this test. The controller's and
//! clipboard's own files are changed with `uqctl pad` and `uqctl clip`, as Settings does.

mod common;

use common::{connect, private_bus, serve_uqd};
use serde_json::Value;
use std::collections::BTreeMap;
use uq_core::client::DesktopProxy;
use uq_core::settings::{SECTION_DOMAINS, SETTING_KEYS};

/// The path of every switch and number in `v`.
fn leaves(v: &Value, at: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    match v {
        Value::Object(o) => {
            for (k, child) in o {
                at.push(k.clone());
                leaves(child, at, out);
                at.pop();
            }
        }
        Value::Bool(_) | Value::Number(_) => out.push(at.clone()),
        _ => {}
    }
}

fn at_mut<'a>(v: &'a mut Value, path: &[String]) -> &'a mut Value {
    path.iter().fold(v, |v, k| &mut v[k.as_str()])
}

/// Other values to try for a leaf: a switch flipped, a number a step either way.
fn others(v: &Value) -> Vec<Value> {
    match v {
        Value::Bool(b) => vec![Value::Bool(!b)],
        Value::Number(n) if n.is_f64() => {
            let f = n.as_f64().unwrap();
            vec![(f + 0.1).into(), (f - 0.1).into()]
        }
        Value::Number(n) => {
            let i = n.as_i64().unwrap_or(0);
            vec![(i + 1).into(), (i - 1).into()]
        }
        _ => vec![],
    }
}

const LISTS: [(&str, &str); 6] = [
    ("env", r#"{"vars":[{"name":"FOO","value":"1"}]}"#),
    (
        "rules",
        r#"{"window":[{"name":"Pavucontrol floats","enabled":true,
            "match":{"class":"^pavucontrol$"},"effects":{"float":true}}],"layer":[],"workspace":[]}"#,
    ),
    (
        "keybinds",
        r#"{"overrides":[],"custom":[{"name":"Screenshot","combo":"SUPER + SHIFT + P",
            "action":{"kind":"command","command":"grim ~/shot.png"}}]}"#,
    ),
    (
        "autostart",
        r#"{"files":[],"added":[{"name":"Foo","app":"foo.desktop"}]}"#,
    ),
    ("look", r#"{"gaps_in":9,"blur":true}"#),
    (
        "layouts",
        r#"{"default":"master","workspaces":{"3":"master"}}"#,
    ),
];

type Sections = BTreeMap<String, Value>;

async fn sections(proxy: &DesktopProxy<'_>) -> Sections {
    let mut all = Sections::new();
    for d in SECTION_DOMAINS {
        let text = proxy.get_section(d).await.unwrap();
        all.insert(d.to_string(), serde_json::from_str(&text).unwrap());
    }
    // The settings outside the sections (idle, night light, pointer and the rest), the theme.
    let settings = proxy.get_settings().await.unwrap();
    all.insert("settings".into(), serde_json::from_str(&settings).unwrap());
    let (theme, variant) = proxy.get_theme().await.unwrap();
    all.insert("theme".into(), serde_json::json!([theme, variant]));
    all
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_section_resets_and_comes_back() {
    let bus = private_bus();
    let root = tempfile::tempdir().unwrap();
    let _uqd = serve_uqd(&bus, root.path()).await;
    let config = root.path().join("config");
    let uqctl = |args: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_uqctl"))
            .args(args)
            .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
            .env("XDG_CONFIG_HOME", &config)
            .env("XDG_RUNTIME_DIR", root.path().join("run"))
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "uqctl {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let conn = connect(&bus).await;
    let proxy = DesktopProxy::new(&conn).await.unwrap();
    let defaults = sections(&proxy).await;

    // Change every switch and number uqd accepts a change to.
    let mut changed = 0;
    for d in SECTION_DOMAINS {
        let mut paths = Vec::new();
        leaves(&defaults[d], &mut Vec::new(), &mut paths);
        for path in paths {
            let mut now: Value =
                serde_json::from_str(&proxy.get_section(d).await.unwrap()).unwrap();
            let before = at_mut(&mut now, &path).clone();
            for other in others(&before) {
                *at_mut(&mut now, &path) = other;
                if proxy.set_section(d, &now.to_string(), "test").await.is_ok() {
                    changed += 1;
                    break;
                }
            }
        }
    }
    for key in SETTING_KEYS {
        let path: Vec<String> = key.split('.').map(String::from).collect();
        let before = at_mut(&mut defaults["settings"].clone(), &path).clone();
        for other in others(&before) {
            let json = other.to_string();
            if proxy.set_setting(key, &json, "test").await.is_ok() {
                changed += 1;
                break;
            }
        }
    }
    // The sections that are lists, which the loop above can't change.
    for (domain, json) in LISTS {
        proxy
            .set_section(domain, json, "test")
            .await
            .unwrap_or_else(|e| panic!("{domain}: {e}"));
    }
    proxy.set_theme("graphite", "light", "test").await.unwrap();
    let mine = sections(&proxy).await;
    let differing: Vec<_> = mine.keys().filter(|d| mine[*d] != defaults[*d]).collect();
    assert!(changed >= 50, "only {changed} settings could be changed");
    assert!(differing.len() >= 12, "only {differing:?} differ");

    uqctl(&["pad", "config", "set", "pointer_speed", "2"]);
    uqctl(&["clip", "config", "set", "max_items", "7"]);
    let pad = config.join("uq/uqpad.toml");
    let clip = config.join("uq/uqlip.toml");
    let files = || {
        (
            std::fs::read_to_string(&pad).ok(),
            std::fs::read_to_string(&clip).ok(),
        )
    };
    let my_files = files();
    assert!(my_files.0.is_some() && my_files.1.is_some());

    let file = root.path().join("backup.toml");
    uqctl(&["backup", "save", file.to_str().unwrap()]);

    uqctl(&["reset", "--yes"]);
    assert_eq!(sections(&proxy).await, defaults);
    assert_eq!(files(), (None, None));

    uqctl(&["backup", "restore", file.to_str().unwrap()]);
    assert_eq!(sections(&proxy).await, mine);
    assert_eq!(files(), my_files);

    // The restore point a reset saves brings everything back as well.
    uqctl(&["reset", "--yes"]);
    assert_eq!(sections(&proxy).await, defaults);
    let list = uqctl(&["restore", "list"]);
    let id = list
        .lines()
        .find(|l| l.contains("auto:before_reset"))
        .and_then(|l| l.split_whitespace().next())
        .unwrap_or_else(|| panic!("no before_reset point in:\n{list}"));
    uqctl(&["restore", id]);
    assert_eq!(sections(&proxy).await, mine);
    assert_eq!(files(), my_files);
}
