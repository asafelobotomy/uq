//! The QML object of the pages that only flip plain settings (Accessibility, Night light,
//! pointer options): [`PrefsState`] driven by `crate::model_core`.
//!
//! This file sits in `src/` because cxx-qt-build supports one directory of bridge files per QML
//! module (QTBUG-93443), and `app.rs` and `window.rs` are there.

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::model_core::{self, Follow, ModelCore, PageModel};
use crate::pages::prefs::{Op, PrefsState};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// `{brightness, screens, night, a11y, pointer, reduce_motion, has_location, zoom_keys}`; `{}` until uqd has
        /// been read.
        #[qproperty(QString, state_json)]
        /// The message of the last refused change, "" when there is none.
        #[qproperty(QString, error)]
        /// Whether a request to uqd is in flight.
        #[qproperty(bool, busy)]
        type PrefsModel = super::PrefsModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut PrefsModel>);

        /// One setting by its key (`night.enabled`, `a11y.zoom`, …), the value as JSON.
        #[qinvokable]
        fn set_setting(self: Pin<&mut PrefsModel>, key: &QString, json_value: &QString);

        /// Look for desktop monitors that take brightness commands (slow).
        #[qinvokable]
        fn find_screens(self: Pin<&mut PrefsModel>);
    }

    impl cxx_qt::Threading for PrefsModel {}
    impl cxx_qt::Initialize for PrefsModel {}
}

use qobject::PrefsModel;

pub struct PrefsModelRust {
    state_json: QString,
    error: QString,
    busy: bool,
    core: ModelCore<PrefsState>,
}

impl Default for PrefsModelRust {
    fn default() -> Self {
        Self {
            state_json: QString::from("{}"),
            error: QString::default(),
            busy: false,
            core: ModelCore::new(PrefsState::new),
        }
    }
}

impl PageModel for PrefsModel {
    type Logic = PrefsState;
    const FOLLOW: Follow = Follow {
        sections: &["keybinds"],
        theme: false,
        settings: true,
        history: false,
        monitors: false,
        profiles: false,
        autostart: false,
        themes: false,
    };

    fn core(&self) -> &ModelCore<PrefsState> {
        &self.rust().core
    }
    fn core_mut(self: Pin<&mut Self>) -> &mut ModelCore<PrefsState> {
        &mut self.rust_mut().get_mut().core
    }
    fn show_busy(self: Pin<&mut Self>, busy: bool) {
        self.set_busy(busy);
    }
    fn show_error(self: Pin<&mut Self>, e: QString) {
        self.set_error(e);
    }
    fn show_state(self: Pin<&mut Self>, json: QString) {
        self.set_state_json(json);
    }
}

impl cxx_qt::Initialize for PrefsModel {
    fn initialize(self: Pin<&mut Self>) {
        model_core::initialize(self);
    }
}

impl PrefsModel {
    fn refresh(self: Pin<&mut Self>) {
        model_core::start(self, Op::Refresh);
    }

    fn find_screens(self: Pin<&mut Self>) {
        model_core::start(self, Op::FindScreens);
    }

    fn set_setting(self: Pin<&mut Self>, key: &QString, json_value: &QString) {
        match serde_json::from_str(&json_value.to_string()) {
            Ok(value) => model_core::start(
                self,
                Op::SetSetting {
                    key: key.to_string(),
                    value,
                },
            ),
            Err(e) => self.set_error(QString::from(&format!("{key}: not valid JSON ({e})"))),
        }
    }
}
