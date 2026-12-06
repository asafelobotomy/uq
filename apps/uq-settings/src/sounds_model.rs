//! The QML object of Settings › Sound › Sounds: [`SoundsState`] driven by `crate::model_core`.
//!
//! This file sits in `src/` because cxx-qt-build supports one directory of bridge files per QML
//! module (QTBUG-93443), and `app.rs` and `window.rs` are there.

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::model_core::{self, Follow, ModelCore, PageModel};
use crate::pages::sounds::{Op, SoundsState, choice_for_file};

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
        /// `{enabled, pack, volume, packs, groups, events, themes}` (`uq_core::sound::catalog`,
        /// each event with `heard`); `{}` until uqd has been read.
        #[qproperty(QString, state_json)]
        /// The message of the last refused change, "" when there is none.
        #[qproperty(QString, error)]
        /// Whether a request to uqd is in flight.
        #[qproperty(bool, busy)]
        type SoundsModel = super::SoundsModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut SoundsModel>);
        /// `sounds.enabled`, `sounds.pack` or `sounds.volume`, the value as JSON.
        #[qinvokable]
        fn set_setting(self: Pin<&mut SoundsModel>, key: &QString, json_value: &QString);
        #[qinvokable]
        fn set_group(self: Pin<&mut SoundsModel>, id: &QString, on: bool);
        /// `pack`, `none`, `pack:<id>`, or "" for the event's default.
        #[qinvokable]
        fn set_event(self: Pin<&mut SoundsModel>, name: &QString, choice: &QString);
        /// A file picked in the file dialog (a `file://` URL) for one event.
        #[qinvokable]
        fn choose_file(self: Pin<&mut SoundsModel>, name: &QString, url: &QString);
        #[qinvokable]
        fn reset_choices(self: Pin<&mut SoundsModel>);
        #[qinvokable]
        fn preview(self: Pin<&mut SoundsModel>, pack: &QString, name: &QString);
        #[qinvokable]
        fn play_event(self: Pin<&mut SoundsModel>, name: &QString);
    }

    impl cxx_qt::Threading for SoundsModel {}
    impl cxx_qt::Initialize for SoundsModel {}
}

use qobject::SoundsModel;

pub struct SoundsModelRust {
    state_json: QString,
    error: QString,
    busy: bool,
    core: ModelCore<SoundsState>,
}

impl Default for SoundsModelRust {
    fn default() -> Self {
        Self {
            state_json: QString::from("{}"),
            error: QString::default(),
            busy: false,
            core: ModelCore::new(SoundsState::new),
        }
    }
}

impl PageModel for SoundsModel {
    type Logic = SoundsState;
    const FOLLOW: Follow = Follow {
        sections: &[],
        theme: false,
        settings: true,
        history: false,
        monitors: false,
        profiles: false,
        autostart: false,
        themes: false,
    };

    fn core(&self) -> &ModelCore<SoundsState> {
        &self.rust().core
    }
    fn core_mut(self: Pin<&mut Self>) -> &mut ModelCore<SoundsState> {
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

impl cxx_qt::Initialize for SoundsModel {
    fn initialize(self: Pin<&mut Self>) {
        model_core::initialize(self);
    }
}

impl SoundsModel {
    fn refresh(self: Pin<&mut Self>) {
        model_core::start(self, Op::Refresh);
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

    fn set_group(self: Pin<&mut Self>, id: &QString, on: bool) {
        model_core::start(
            self,
            Op::SetGroup {
                id: id.to_string(),
                on,
            },
        );
    }

    fn set_event(self: Pin<&mut Self>, name: &QString, choice: &QString) {
        let (name, choice) = (name.to_string(), choice.to_string());
        model_core::start(self, Op::SetEvent { name, choice });
    }

    fn choose_file(self: Pin<&mut Self>, name: &QString, url: &QString) {
        match choice_for_file(&url.to_string()) {
            Some(choice) => model_core::start(
                self,
                Op::SetEvent {
                    name: name.to_string(),
                    choice,
                },
            ),
            None => self.set_error(QString::from(
                "That file can't be used: pick an .oga, .ogg, .wav, .flac or .opus sound file.",
            )),
        }
    }

    fn reset_choices(self: Pin<&mut Self>) {
        model_core::start(self, Op::ResetChoices);
    }

    fn preview(self: Pin<&mut Self>, pack: &QString, name: &QString) {
        let (pack, name) = (pack.to_string(), name.to_string());
        model_core::start(self, Op::Preview { pack, name });
    }

    fn play_event(self: Pin<&mut Self>, name: &QString) {
        model_core::start(
            self,
            Op::PlayEvent {
                name: name.to_string(),
            },
        );
    }
}
