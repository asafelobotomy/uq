//! The QML object behind **Highlight changed settings**: [`ChangesState`] driven by
//! `crate::model_core`. A singleton: the window's switch, the sidebar's dots and every page's rows
//! share it.
//!
//! This file sits in `src/` because cxx-qt-build supports one directory of bridge files per QML
//! module (QTBUG-93443), and `app.rs` and `window.rs` are there.

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::model_core::{self, Follow, ModelCore, PageModel};
use crate::pages::changes::{ChangesState, Op};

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
        #[qml_singleton]
        /// `{highlight, changed: {settingId: default}, pages}` (see `pages::changes`); `{}` until
        /// uqd has been read.
        #[qproperty(QString, state_json)]
        /// The message of the last refused change, "" when there is none.
        #[qproperty(QString, error)]
        /// Whether a request to uqd is in flight.
        #[qproperty(bool, busy)]
        type ChangesModel = super::ChangesModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut ChangesModel>);

        /// Put the row with this `settingId` back to its default.
        #[qinvokable]
        fn reset(self: Pin<&mut ChangesModel>, id: &QString);

        /// Turn **Highlight changed settings** on or off.
        #[qinvokable]
        fn set_highlight(self: Pin<&mut ChangesModel>, on: bool);
    }

    impl cxx_qt::Threading for ChangesModel {}
    impl cxx_qt::Initialize for ChangesModel {}
}

use qobject::ChangesModel;

pub struct ChangesModelRust {
    state_json: QString,
    error: QString,
    busy: bool,
    core: ModelCore<ChangesState>,
}

impl Default for ChangesModelRust {
    fn default() -> Self {
        Self {
            state_json: QString::from("{}"),
            error: QString::default(),
            busy: false,
            core: ModelCore::new(ChangesState::new),
        }
    }
}

impl PageModel for ChangesModel {
    type Logic = ChangesState;
    const FOLLOW: Follow = Follow {
        sections: &[
            "appearance",
            "look",
            "layouts",
            "shell",
            "input",
            "compat",
            "autostart",
        ],
        theme: true,
        settings: true,
        history: false,
        monitors: false,
        profiles: false,
        autostart: false,
        themes: false,
    };

    fn core(&self) -> &ModelCore<ChangesState> {
        &self.rust().core
    }
    fn core_mut(self: Pin<&mut Self>) -> &mut ModelCore<ChangesState> {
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

impl cxx_qt::Initialize for ChangesModel {
    fn initialize(self: Pin<&mut Self>) {
        model_core::initialize(self);
    }
}

impl ChangesModel {
    fn refresh(self: Pin<&mut Self>) {
        model_core::start(self, Op::Refresh);
    }

    fn reset(self: Pin<&mut Self>, id: &QString) {
        model_core::start(self, Op::Reset { id: id.to_string() });
    }

    fn set_highlight(self: Pin<&mut Self>, on: bool) {
        model_core::start(self, Op::SetHighlight { on });
    }
}
