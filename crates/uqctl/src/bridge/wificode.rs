//! A QR code that lets a phone join the Wi-Fi this computer is on, or the hotspot it runs
//! (`WifiCodes`). NetworkManager hands over the password, which asks for an administrator where
//! the system is set up that way. Only the drawn code goes to the shell, never the password by
//! itself, and nothing is written down.

use std::collections::HashMap;

use qrcodegen::{QrCode, QrCodeEcc};
use serde_json::{Value, json};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, proxy};

type Settings = HashMap<String, HashMap<String, OwnedValue>>;

const WIFI: &str = "802-11-wireless";
const SECURITY: &str = "802-11-wireless-security";

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait Manager {
    #[zbus(property(emits_changed_signal = "false"))]
    fn active_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Connection.Active",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Active {
    #[zbus(property(emits_changed_signal = "false"), name = "Type")]
    fn kind(&self) -> zbus::Result<String>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn connection(&self) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Profile {
    fn get_settings(&self) -> zbus::Result<Settings>;
    fn get_secrets(&self, setting: &str) -> zbus::Result<Settings>;
}

fn text(s: &Settings, group: &str, key: &str) -> Option<String> {
    let v = s.get(group)?.get(key)?;
    <&str>::try_from(v).ok().map(str::to_string)
}

fn ssid(s: &Settings) -> Option<String> {
    let v = s.get(WIFI)?.get("ssid")?.try_clone().ok()?;
    String::from_utf8(Vec::<u8>::try_from(v).ok()?)
        .ok()
        .filter(|s| !s.is_empty())
}

/// `\`, `;`, `,`, `:` and `"` mean something in the code, so they are escaped.
fn escape(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            let mark = matches!(c, '\\' | ';' | ',' | ':' | '"').then_some('\\');
            mark.into_iter().chain([c])
        })
        .collect()
}

/// What the code says: `WIFI:T:WPA;S:name;P:password;;`. Err says why there is none.
fn payload(s: &Settings, secrets: &Settings) -> Result<String, String> {
    let name = ssid(s).ok_or("the network's name can't be written in a code")?;
    let hidden = s
        .get(WIFI)
        .and_then(|w| w.get("hidden"))
        .is_some_and(|v| bool::try_from(v).unwrap_or(false));
    let (kind, key) = match text(s, SECURITY, "key-mgmt").as_deref() {
        None => ("nopass", None),
        Some("wpa-psk" | "sae") => ("WPA", Some("psk")),
        Some("none") => ("WEP", Some("wep-key0")),
        Some("owe") => ("nopass", None),
        Some(_) => return Err("it asks each person to sign in, so a code can't let one in".into()),
    };
    let mut out = format!("WIFI:T:{kind};S:{};", escape(&name));
    if let Some(key) = key {
        let secret = text(secrets, SECURITY, key).ok_or("its password isn't kept here")?;
        out += &format!("P:{};", escape(&secret));
    }
    if hidden {
        out += "H:true;";
    }
    Ok(out + ";")
}

/// The code's squares, a row a string: "1" dark, "0" light.
fn squares(text: &str) -> Option<Vec<String>> {
    let qr = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let n = qr.size();
    Some(
        (0..n)
            .map(|y| {
                (0..n)
                    .map(|x| if qr.get_module(x, y) { '1' } else { '0' })
                    .collect()
            })
            .collect(),
    )
}

/// `[{name, hotspot, rows}]`, or `error` in place of `rows`, for each Wi-Fi network this
/// computer is on or gives out.
async fn codes_on(conn: &Connection) -> Result<Value, String> {
    let say = |e: zbus::Error| format!("NetworkManager: {e}");
    let manager = ManagerProxy::new(conn).await.map_err(say)?;
    let mut out = Vec::new();
    for path in manager.active_connections().await.map_err(say)? {
        let active = ActiveProxy::builder(conn).path(path).build().await;
        let Ok(active) = active else { continue };
        // One that has just gone is no reason to lose the others.
        if active.kind().await.ok().as_deref() != Some(WIFI) {
            continue;
        }
        let Ok(at) = active.connection().await else {
            continue;
        };
        let profile = ProfileProxy::builder(conn).path(at).build().await;
        let Ok(profile) = profile else { continue };
        let Ok(s) = profile.get_settings().await else {
            continue;
        };
        let secrets = if s.contains_key(SECURITY) {
            profile.get_secrets(SECURITY).await.unwrap_or_default()
        } else {
            Settings::new()
        };
        let mut row = json!({
            "name": ssid(&s).unwrap_or_default(),
            "hotspot": text(&s, WIFI, "mode").as_deref() == Some("ap"),
        });
        match payload(&s, &secrets).map(|p| squares(&p)) {
            Ok(Some(rows)) => row["rows"] = json!(rows),
            Ok(None) => row["error"] = json!("its name and password don't fit in a code"),
            Err(e) => row["error"] = json!(e),
        }
        out.push(row);
    }
    Ok(Value::Array(out))
}

pub(crate) async fn codes() -> Result<Value, String> {
    let conn = Connection::system()
        .await
        .map_err(|e| format!("the system bus: {e}"))?;
    codes_on(&conn).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use uq_core::test_bus::{connect, private_bus};
    use zbus::zvariant::Value as V;

    fn settings(list: &[(&str, &[(&str, V<'_>)])]) -> Settings {
        list.iter()
            .map(|(group, keys)| {
                let keys = keys
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.try_to_owned().unwrap()))
                    .collect();
                (group.to_string(), keys)
            })
            .collect()
    }

    fn home(mgmt: &str) -> Settings {
        settings(&[
            (WIFI, &[("ssid", V::from(b"My; home".to_vec()))]),
            (SECURITY, &[("key-mgmt", V::from(mgmt))]),
        ])
    }

    #[test]
    fn the_code_says_name_and_password_with_marks_escaped() {
        let secret = settings(&[(SECURITY, &[("psk", V::from("a:b\"c"))])]);
        assert_eq!(
            payload(&home("wpa-psk"), &secret).unwrap(),
            "WIFI:T:WPA;S:My\\; home;P:a\\:b\\\"c;;"
        );
        assert!(payload(&home("wpa-psk"), &Settings::new()).is_err());
        assert!(payload(&home("wpa-eap"), &secret).is_err());
        let open = settings(&[(
            WIFI,
            &[
                ("ssid", V::from(b"cafe".to_vec())),
                ("hidden", V::from(true)),
            ],
        )]);
        assert_eq!(
            payload(&open, &Settings::new()).unwrap(),
            "WIFI:T:nopass;S:cafe;H:true;;"
        );
    }

    #[test]
    fn the_squares_can_be_read_back() {
        let said = "WIFI:T:WPA;S:Home;P:correct horse;;";
        let rows = squares(said).unwrap();
        // As a screen shows it: a light border of four squares, six pixels a square.
        let (n, px) = (rows.len() + 8, 6);
        let dark = |x: usize, y: usize| {
            let at = |v: usize| (v / px).checked_sub(4);
            at(y)
                .and_then(|r| rows.get(r))
                .zip(at(x))
                .is_some_and(|(r, c)| r.as_bytes().get(c) == Some(&b'1'))
        };
        let mut img = rqrr::PreparedImage::prepare_from_greyscale(n * px, n * px, |x, y| {
            if dark(x, y) { 0 } else { 255 }
        });
        let grids = img.detect_grids();
        assert_eq!(grids.len(), 1);
        assert_eq!(grids[0].decode().unwrap().1, said);
    }

    struct FakeManager;
    #[zbus::interface(name = "org.freedesktop.NetworkManager")]
    impl FakeManager {
        #[zbus(property)]
        fn active_connections(&self) -> Vec<OwnedObjectPath> {
            ["/a/wired", "/a/wifi"]
                .map(|p| OwnedObjectPath::try_from(p).unwrap())
                .to_vec()
        }
    }
    struct FakeActive(&'static str);
    #[zbus::interface(name = "org.freedesktop.NetworkManager.Connection.Active")]
    impl FakeActive {
        #[zbus(property, name = "Type")]
        fn kind(&self) -> String {
            self.0.into()
        }
        #[zbus(property)]
        fn connection(&self) -> OwnedObjectPath {
            OwnedObjectPath::try_from("/s/1").unwrap()
        }
    }
    struct FakeProfile;
    #[zbus::interface(name = "org.freedesktop.NetworkManager.Settings.Connection")]
    impl FakeProfile {
        fn get_settings(&self) -> Settings {
            home("sae")
        }
        fn get_secrets(&self, setting: &str) -> Settings {
            settings(&[(setting, &[("psk", V::from("pw"))])])
        }
    }

    #[tokio::test]
    async fn only_wifi_gets_a_code() {
        let bus = private_bus();
        let (nm, us) = (connect(&bus).await, connect(&bus).await);
        let at = nm.object_server();
        at.at("/org/freedesktop/NetworkManager", FakeManager)
            .await
            .unwrap();
        at.at("/a/wired", FakeActive("802-3-ethernet"))
            .await
            .unwrap();
        at.at("/a/wifi", FakeActive(WIFI)).await.unwrap();
        at.at("/s/1", FakeProfile).await.unwrap();
        nm.request_name("org.freedesktop.NetworkManager")
            .await
            .unwrap();
        let out = codes_on(&us).await.unwrap();
        assert_eq!(out.as_array().unwrap().len(), 1);
        assert_eq!(out[0]["name"], "My; home");
        assert_eq!(out[0]["hotspot"], false);
        assert_eq!(
            out[0]["rows"],
            json!(squares("WIFI:T:WPA;S:My\\; home;P:pw;;").unwrap())
        );
    }
}
