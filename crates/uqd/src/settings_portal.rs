//! uQ's Settings portal backend: `org.freedesktop.impl.portal.Settings` beside the Background
//! one (`background.rs`), routed by `Settings=uqd;gtk` in `uq-portals.conf`.
//!
//! Firefox, Chromium and Electron apps, libadwaita and GTK 4 apps and Qt 6 read the desktop's
//! look through this portal, and Flatpak apps can read nothing else. xdg-desktop-portal merges
//! every backend listed, the first one winning for a key, so uqd's answers come before the GTK
//! backend's. uqd answers:
//! - `org.freedesktop.appearance`: `color-scheme` from the theme's variant, `accent-color` from
//!   its accent colour, `reduced-motion` from Settings › Accessibility › Reduce motion, and
//!   `contrast` from GNOME's high-contrast key. The GTK backend gives only the first and last.
//! - `org.gnome.desktop.interface`, `.a11y.interface`, `.wm.preferences` and `.privacy`: every
//!   key as gsettings has it (uqd sets the theme's fonts, icons and cursor there).
//!
//! `SettingChanged` goes out when the theme or Reduce motion changes, and when one of those
//! gsettings keys does (`gsettings monitor`).

mod gvariant;
mod sources;

pub use gvariant::{listed_line, monitor_line, parse as parse_gvariant, text};
pub use sources::{current_look, follow_desktop, follow_gsettings, load_gsettings, serve};

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use zbus::OwnedVariant;
use zbus::object_server::SignalEmitter;

pub const APPEARANCE: &str = "org.freedesktop.appearance";
pub const A11Y: &str = "org.gnome.desktop.a11y.interface";
/// The GNOME settings passed through, as the GTK backend does.
pub const GNOME_SCHEMAS: [&str; 4] = [
    "org.gnome.desktop.interface",
    A11Y,
    "org.gnome.desktop.wm.preferences",
    "org.gnome.desktop.privacy",
];

/// The portal's `color-scheme`, `contrast` and `reduced-motion` values.
const PREFER_DARK: u32 = 1;
const PREFER_LIGHT: u32 = 2;

pub type Namespaces = HashMap<String, HashMap<String, OwnedVariant>>;

/// Every value the backend answers with, by namespace and key.
#[derive(Default)]
pub struct Store(BTreeMap<String, BTreeMap<String, OwnedVariant>>);

impl Store {
    /// Set one value; whether it changed.
    pub fn set(&mut self, namespace: &str, key: &str, value: OwnedVariant) -> bool {
        let keys = self.0.entry(namespace.to_string()).or_default();
        if keys.get(key) == Some(&value) {
            return false;
        }
        keys.insert(key.to_string(), value);
        true
    }

    pub fn get(&self, namespace: &str, key: &str) -> Option<OwnedVariant> {
        self.0.get(namespace)?.get(key).cloned()
    }

    /// What `ReadAll(namespaces)` answers.
    pub fn read_all(&self, namespaces: &[String]) -> Namespaces {
        self.0
            .iter()
            .filter(|(ns, _)| namespaces.is_empty() || namespaces.iter().any(|p| matches(p, ns)))
            .map(|(ns, keys)| {
                let keys = keys.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                (ns.clone(), keys)
            })
            .collect()
    }
}

/// Whether `pattern` (a namespace, `""` for all, or `org.example.*`) takes in `namespace`.
pub fn matches(pattern: &str, namespace: &str) -> bool {
    match pattern.strip_suffix('*') {
        _ if pattern.is_empty() => true,
        Some(prefix) => namespace.starts_with(prefix),
        None => pattern == namespace,
    }
}

/// uQ's own part of the look.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub dark: bool,
    /// The accent as red, green and blue from 0 to 1.
    pub accent: Option<(f64, f64, f64)>,
    pub reduce_motion: bool,
}

/// `#rrggbb` (or `#rrggbbaa`, alpha ignored) as red, green and blue from 0 to 1.
pub fn rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let h = hex.trim().strip_prefix('#')?;
    if !(h.len() == 6 || h.len() == 8) || !h.is_ascii() {
        return None;
    }
    let c = |i: usize| {
        u8::from_str_radix(&h[i..i + 2], 16)
            .ok()
            .map(|v| f64::from(v) / 255.0)
    };
    Some((c(0)?, c(2)?, c(4)?))
}

/// `org.freedesktop.appearance`'s keys for `look`.
pub fn appearance(look: &Look) -> Vec<(&'static str, OwnedVariant)> {
    let mut out = vec![
        (
            "color-scheme",
            OwnedVariant::from(if look.dark { PREFER_DARK } else { PREFER_LIGHT }),
        ),
        (
            "reduced-motion",
            OwnedVariant::from(u32::from(look.reduce_motion)),
        ),
    ];
    if let Some(c) = look.accent
        && let Ok(v) = zbus::Variant::from(c).try_into_owned()
    {
        out.push(("accent-color", v));
    }
    out
}

/// The values and, once served, the bus to tell about changes.
#[derive(Clone, Default)]
pub struct Portal {
    store: Arc<Mutex<Store>>,
    emitter: Option<SignalEmitter<'static>>,
}

impl Portal {
    pub fn iface(&self) -> SettingsIface {
        SettingsIface {
            store: self.store.clone(),
        }
    }

    pub fn with_emitter(mut self, emitter: SignalEmitter<'static>) -> Portal {
        self.emitter = Some(emitter);
        self
    }

    pub fn get(&self, namespace: &str, key: &str) -> Option<OwnedVariant> {
        self.store.lock().ok()?.get(namespace, key)
    }

    /// Set one value, and send `SettingChanged` when it changed. GNOME's high-contrast key is
    /// also the portal's `contrast`.
    pub async fn put(&self, namespace: &str, key: &str, value: OwnedVariant) {
        let contrast = (namespace == A11Y && key == "high-contrast")
            .then(|| bool::try_from(&value).ok())
            .flatten()
            .map(|on| (APPEARANCE, "contrast", OwnedVariant::from(u32::from(on))));
        for (namespace, key, value) in std::iter::once((namespace, key, value)).chain(contrast) {
            let changed = self
                .store
                .lock()
                .is_ok_and(|mut s| s.set(namespace, key, value.clone()));
            if changed && let Some(e) = &self.emitter {
                let _ = SettingsIface::setting_changed(e, namespace, key, &value).await;
            }
        }
    }

    pub async fn put_look(&self, look: &Look) {
        for (key, value) in appearance(look) {
            self.put(APPEARANCE, key, value).await;
        }
    }
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.portal.Error")]
pub enum PortalError {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotFound(String),
}

pub struct SettingsIface {
    store: Arc<Mutex<Store>>,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Settings")]
impl SettingsIface {
    async fn read_all(&self, namespaces: Vec<String>) -> Namespaces {
        let all = namespaces.iter().any(String::is_empty);
        let patterns = if all { &[][..] } else { &namespaces[..] };
        self.store
            .lock()
            .map(|s| s.read_all(patterns))
            .unwrap_or_default()
    }

    async fn read(&self, namespace: &str, key: &str) -> Result<OwnedVariant, PortalError> {
        self.store
            .lock()
            .ok()
            .and_then(|s| s.get(namespace, key))
            .ok_or_else(|| PortalError::NotFound(format!("no setting {namespace} {key}")))
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }

    #[zbus(signal)]
    pub async fn setting_changed(
        emitter: &SignalEmitter<'_>,
        namespace: &str,
        key: &str,
        value: &OwnedVariant,
    ) -> zbus::Result<()>;
}

#[cfg(test)]
mod tests;
