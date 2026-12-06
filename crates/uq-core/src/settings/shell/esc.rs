//! `shell.esc_close`: what Esc does to a popup window its app leaves open.

use serde::{Deserialize, Deserializer, Serialize};

/// What Esc does to a popup window its app leaves open (shell/windows/WindowButtons.qml). Esc
/// always reaches the app first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EscClose {
    /// A second Esc within a second closes it; a hint asks for it.
    #[default]
    Twice,
    /// uQ closes it a moment after the first Esc.
    Once,
    /// Esc is left to the app.
    Off,
}

impl EscClose {
    pub const NAMES: [&str; 3] = ["twice", "once", "off"];
}

pub(super) fn lenient_esc_close<'de, D: Deserializer<'de>>(d: D) -> Result<EscClose, D::Error> {
    super::lenient_or(d, EscClose::default)
}
