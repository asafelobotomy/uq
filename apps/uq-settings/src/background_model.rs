//! Startup › Background's QML object: [`BackgroundState`] driven by `crate::model_core`.
//!
//! This file sits in `src/` because cxx-qt-build supports one directory of bridge files per QML
//! module (QTBUG-93443).

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::model_core::{self, Follow, ModelCore, PageModel};
use crate::pages::background::{BackgroundState, Op};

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
        /// `{apps: [{id, name, icon, allowed}], error?}` (see `pages::background`).
        #[qproperty(QString, state_json)]
        /// The message of the last refused request, "" when there is none.
        #[qproperty(QString, error)]
        /// Whether a request is in flight.
        #[qproperty(bool, busy)]
        type BackgroundModel = super::BackgroundModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut BackgroundModel>);

        /// Let `app` run in the background, or not.
        #[qinvokable]
        fn set_allowed(self: Pin<&mut BackgroundModel>, app: &QString, on: bool);
    }

    impl cxx_qt::Threading for BackgroundModel {}
    impl cxx_qt::Initialize for BackgroundModel {}
}

use qobject::BackgroundModel;

pub struct BackgroundModelRust {
    state_json: QString,
    error: QString,
    busy: bool,
    core: ModelCore<BackgroundState>,
}

impl Default for BackgroundModelRust {
    fn default() -> Self {
        Self {
            state_json: QString::from("{}"),
            error: QString::default(),
            busy: false,
            core: ModelCore::new(BackgroundState::new),
        }
    }
}

impl PageModel for BackgroundModel {
    type Logic = BackgroundState;
    const FOLLOW: Follow = Follow {
        sections: &[],
        theme: false,
        settings: false,
        history: false,
        monitors: false,
        profiles: false,
        autostart: false,
        themes: false,
    };

    fn core(&self) -> &ModelCore<BackgroundState> {
        &self.rust().core
    }
    fn core_mut(self: Pin<&mut Self>) -> &mut ModelCore<BackgroundState> {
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

impl cxx_qt::Initialize for BackgroundModel {
    fn initialize(self: Pin<&mut Self>) {
        model_core::initialize(self);
    }
}

impl BackgroundModel {
    fn refresh(self: Pin<&mut Self>) {
        model_core::start(self, Op::Refresh);
    }

    fn set_allowed(self: Pin<&mut Self>, app: &QString, on: bool) {
        let app = app.to_string();
        model_core::start(self, Op::SetAllowed { app, on });
    }
}
