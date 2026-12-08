//! The Settings portal backend over a private bus: what it answers, and the changes it sends
//! when the theme, Reduce motion or a GNOME setting changes.

use futures_util::StreamExt;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use uq_core::history::Origin;
use uq_core::test_bus::private_bus;
use uq_core::theme::Variant;
use uqd::compositor::fake::FakeCompositor;
use uqd::service::Desktop;
use uqd::system::FakeSystem;
use zbus::OwnedVariant;

const IFACE: &str = "org.freedesktop.impl.portal.Settings";
const PATH: &str = "/org/freedesktop/portal/desktop";
const APPEARANCE: &str = "org.freedesktop.appearance";

type All = HashMap<String, HashMap<String, OwnedVariant>>;

/// A gsettings that lists two interface keys and the high-contrast key, and reports one
/// change to the font once `go` exists.
fn fake_gsettings(dir: &Path) -> PathBuf {
    let go = dir.join("go");
    let path = dir.join("gsettings");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\n\
             case \"$1 $2\" in\n\
             'list-recursively org.gnome.desktop.interface')\n\
               echo \"org.gnome.desktop.interface font-name 'Inter 11'\"\n\
               echo 'org.gnome.desktop.interface cursor-size 24' ;;\n\
             'list-recursively org.gnome.desktop.a11y.interface')\n\
               echo 'org.gnome.desktop.a11y.interface high-contrast true' ;;\n\
             'monitor org.gnome.desktop.interface')\n\
               while [ ! -e '{go}' ]; do sleep 0.05; done\n\
               echo \"font-name: 'Noto Sans 12'\"\n\
               exec sleep 60 ;;\n\
             monitor*) exec sleep 60 ;;\n\
             esac\n",
            go = go.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    // Another test thread's fork can hold the file open for writing a moment longer.
    for _ in 0..250 {
        match std::process::Command::new(&path).arg("check").status() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(Duration::from_millis(20))
            }
            _ => break,
        }
    }
    path
}

async fn next_change(
    stream: &mut zbus::proxy::SignalStream<'_>,
    namespace: &str,
    key: &str,
) -> OwnedVariant {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let msg = stream.next().await.unwrap();
            let (ns, k, v): (String, String, OwnedVariant) = msg.body().deserialize().unwrap();
            if ns == namespace && k == key {
                return v;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("no SettingChanged for {namespace} {key}"))
}

#[tokio::test]
async fn answers_and_follows_the_theme_and_gsettings() {
    let dir = tempfile::tempdir().unwrap();
    let bus = private_bus();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = uq_core::paths::Paths::under(&dir.path().join("root"));
    paths.themes_dir = repo.join("themes");
    paths.templates_dir = repo.join("templates");
    let desktop = Desktop::new(
        paths,
        Arc::new(FakeCompositor::running()),
        Arc::new(FakeSystem::default()),
    )
    .unwrap();
    let (conn, shared) = uqd::dbus::serve(
        zbus::connection::Builder::address(bus.address.as_str()),
        desktop,
    )
    .await
    .unwrap();
    shared
        .lock()
        .await
        .set_theme("dracula", Variant::Dark, Origin::Settings)
        .await
        .unwrap();
    let gsettings = fake_gsettings(dir.path());
    uqd::settings_portal::serve(&conn, shared.clone(), gsettings).await;

    let client = zbus::connection::Builder::address(bus.address.as_str())
        .build()
        .await
        .unwrap();
    let proxy = zbus::Proxy::new(&client, uqd::dbus::NAME, PATH, IFACE)
        .await
        .unwrap();
    let mut changes = proxy.receive_signal("SettingChanged").await.unwrap();

    let all: All = proxy
        .call("ReadAll", &(Vec::<String>::new(),))
        .await
        .unwrap();
    let look = &all[APPEARANCE];
    assert_eq!(look["color-scheme"], OwnedVariant::from(1u32));
    assert_eq!(look["reduced-motion"], OwnedVariant::from(0u32));
    assert_eq!(look["contrast"], OwnedVariant::from(1u32));
    assert_eq!(look["accent-color"].value_signature().to_string(), "(ddd)");
    let iface = &all["org.gnome.desktop.interface"];
    assert_eq!(iface["cursor-size"], OwnedVariant::from(24i32));

    let gnome: All = proxy
        .call("ReadAll", &(vec!["org.gnome.*"],))
        .await
        .unwrap();
    assert!(!gnome.contains_key(APPEARANCE));
    assert!(gnome.contains_key("org.gnome.desktop.a11y.interface"));
    let everything: All = proxy.call("ReadAll", &(vec![""],)).await.unwrap();
    assert!(everything.contains_key(APPEARANCE));

    let font: OwnedVariant = proxy
        .call("Read", &("org.gnome.desktop.interface", "font-name"))
        .await
        .unwrap();
    assert_eq!(String::try_from(font).unwrap(), "Inter 11");
    let missing = proxy
        .call::<_, _, OwnedVariant>("Read", &(APPEARANCE, "no-such-key"))
        .await
        .unwrap_err();
    match missing {
        zbus::Error::MethodError(name, _, _) => {
            assert_eq!(name.as_str(), "org.freedesktop.portal.Error.NotFound")
        }
        other => panic!("{other:?}"),
    }
    let version: u32 = proxy.get_property("version").await.unwrap();
    assert_eq!(version, 1);

    // A light theme and Reduce motion reach apps at once.
    shared
        .lock()
        .await
        .set_theme("dracula", Variant::Light, Origin::Settings)
        .await
        .unwrap();
    let scheme = next_change(&mut changes, APPEARANCE, "color-scheme").await;
    assert_eq!(scheme, OwnedVariant::from(2u32));
    shared
        .lock()
        .await
        .set_setting(
            "ui.reduce_motion",
            serde_json::json!(true),
            Origin::Settings,
        )
        .await
        .unwrap();
    let motion = next_change(&mut changes, APPEARANCE, "reduced-motion").await;
    assert_eq!(motion, OwnedVariant::from(1u32));

    // So does a GNOME setting another program changes.
    std::fs::write(dir.path().join("go"), "").unwrap();
    let font = next_change(&mut changes, "org.gnome.desktop.interface", "font-name").await;
    assert_eq!(String::try_from(font).unwrap(), "Noto Sans 12");
}
