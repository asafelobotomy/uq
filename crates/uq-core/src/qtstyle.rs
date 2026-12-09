//! The Qt Widgets style uQ names in other apps' config (qt6ct's `style=`, kdeglobals'
//! `widgetStyle=`): Kvantum with uQ's generated theme, uQ's own style plugin
//! (`native/uq-qstyle`), or Fusion when neither can be used.

use crate::settings::Appearance;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Where the uq package installs its style plugin.
pub const UQ_STYLE_PLUGIN: &str = "/usr/lib/qt6/plugins/styles/libuqstyle.so";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QtStyle {
    #[default]
    Kvantum,
    Uq,
    Fusion,
}

impl QtStyle {
    /// The name Qt knows the style by (`QStyleFactory::create`).
    pub fn name(self) -> &'static str {
        match self {
            QtStyle::Kvantum => "kvantum",
            QtStyle::Uq => "uq",
            QtStyle::Fusion => "Fusion",
        }
    }

    /// The style apps get: the one chosen in `appearance` when it is installed, else Fusion.
    /// `kvantum_base` is whether a Kvantum base theme is installed (`render::kvantum_base`).
    pub fn resolve(a: &Appearance, kvantum_base: bool, uq_plugin: &Path) -> QtStyle {
        if !a.kvantum {
            return QtStyle::Fusion;
        }
        match a.qt_style {
            QtStyle::Kvantum if kvantum_base => QtStyle::Kvantum,
            QtStyle::Uq if uq_plugin.is_file() => QtStyle::Uq,
            _ => QtStyle::Fusion,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn appearance(on: bool, style: QtStyle) -> Appearance {
        Appearance {
            kvantum: on,
            qt_style: style,
            ..Appearance::default()
        }
    }

    #[test]
    fn the_chosen_style_when_installed_else_fusion() {
        let d = tempfile::tempdir().unwrap();
        let plugin = d.path().join("libuqstyle.so");
        let missing = d.path().join("none.so");
        std::fs::write(&plugin, "").unwrap();
        let kv = appearance(true, QtStyle::Kvantum);
        let uq = appearance(true, QtStyle::Uq);
        assert_eq!(QtStyle::resolve(&kv, true, &plugin), QtStyle::Kvantum);
        assert_eq!(QtStyle::resolve(&kv, false, &plugin), QtStyle::Fusion);
        assert_eq!(QtStyle::resolve(&uq, false, &plugin), QtStyle::Uq);
        assert_eq!(QtStyle::resolve(&uq, true, &missing), QtStyle::Fusion);
        let off = appearance(false, QtStyle::Uq);
        assert_eq!(QtStyle::resolve(&off, true, &plugin), QtStyle::Fusion);
        let fusion = appearance(true, QtStyle::Fusion);
        assert_eq!(QtStyle::resolve(&fusion, true, &plugin), QtStyle::Fusion);
    }

    #[test]
    fn names_are_qts() {
        assert_eq!(QtStyle::Kvantum.name(), "kvantum");
        assert_eq!(QtStyle::Uq.name(), "uq");
        assert_eq!(QtStyle::Fusion.name(), "Fusion");
        assert_eq!(serde_json::to_value(QtStyle::Uq).unwrap(), "uq");
    }
}
