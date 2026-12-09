//! The Qt Widgets style uQ names in other apps' config (qt6ct's `style=`, kdeglobals'
//! `widgetStyle=`): uQ's own style plugin (`native/uq-qstyle`), or Fusion when it is switched
//! off or not installed.

use crate::settings::Appearance;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Where the uq package installs its style plugin.
pub const UQ_STYLE_PLUGIN: &str = "/usr/lib/qt6/plugins/styles/libuqstyle.so";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QtStyle {
    /// Settings saved while Kvantum was a choice say `kvantum`: they move to uQ's style.
    #[default]
    #[serde(alias = "kvantum")]
    Uq,
    Fusion,
}

impl QtStyle {
    /// The name Qt knows the style by (`QStyleFactory::create`).
    pub fn name(self) -> &'static str {
        match self {
            QtStyle::Uq => "uq",
            QtStyle::Fusion => "Fusion",
        }
    }

    /// The style apps get: the one chosen in `appearance` when it is installed, else Fusion.
    pub fn resolve(a: &Appearance, uq_plugin: &Path) -> QtStyle {
        match a.qt_style {
            QtStyle::Uq if uq_plugin.is_file() => QtStyle::Uq,
            _ => QtStyle::Fusion,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn appearance(style: QtStyle) -> Appearance {
        Appearance {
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
        let uq = appearance(QtStyle::Uq);
        assert_eq!(QtStyle::resolve(&uq, &plugin), QtStyle::Uq);
        assert_eq!(QtStyle::resolve(&uq, &missing), QtStyle::Fusion);
        let fusion = appearance(QtStyle::Fusion);
        assert_eq!(QtStyle::resolve(&fusion, &plugin), QtStyle::Fusion);
    }

    #[test]
    fn names_are_qts() {
        assert_eq!(QtStyle::Uq.name(), "uq");
        assert_eq!(QtStyle::Fusion.name(), "Fusion");
        assert_eq!(serde_json::to_value(QtStyle::Uq).unwrap(), "uq");
        assert_eq!(serde_json::to_value(QtStyle::Fusion).unwrap(), "fusion");
    }

    #[test]
    fn kvantum_from_older_settings_is_uqs_style() {
        let s: QtStyle = serde_json::from_value(serde_json::json!("kvantum")).unwrap();
        assert_eq!(s, QtStyle::Uq);
    }
}
