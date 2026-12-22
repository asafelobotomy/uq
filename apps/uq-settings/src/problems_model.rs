//! The Problems page's QML object: [`ProblemsState`] driven by `crate::model_core`.

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::model_core::{self, Follow, ModelCore, PageModel};
use crate::pages::problems::{Op, ProblemsState};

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
        /// `{hours, crashes, services, problems, hidden, hiddenServices, errors, other, duplicates,
        /// driveHealth, notice}` (see `pages::problems::view::state`).
        #[qproperty(QString, state_json)]
        /// The message of the last failed request, "" when there is none.
        #[qproperty(QString, error)]
        #[qproperty(bool, busy)]
        type ProblemsModel = super::ProblemsModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut ProblemsModel>);

        /// Copy crash `id`'s report, or a report on now when `id` is "".
        #[qinvokable]
        fn copy_report(self: Pin<&mut ProblemsModel>, id: &QString);

        /// Open crash `id`'s report (or a new one on now, for "") in the text editor.
        #[qinvokable]
        fn open_report(self: Pin<&mut ProblemsModel>, id: &QString);

        /// Hide a crash and the ones like it from the page; every crash for "".
        #[qinvokable]
        fn dismiss(self: Pin<&mut ProblemsModel>, id: &QString);

        /// Leave the problem or stopped service `key` off the page (`on`), or show it again.
        #[qinvokable]
        fn hide(self: Pin<&mut ProblemsModel>, key: &QString, on: bool);

        /// Start the stopped service `unit` again (`system`: the computer's, not this person's).
        #[qinvokable]
        fn start_service(self: Pin<&mut ProblemsModel>, unit: &QString, system: bool);

        /// Run the fix of problem code `code`.
        #[qinvokable]
        fn fix(self: Pin<&mut ProblemsModel>, code: &QString);

        /// Copy a report about the app problem code `code` belongs to.
        #[qinvokable]
        fn report_on(self: Pin<&mut ProblemsModel>, code: &QString);

        /// Look back this many hours.
        #[qinvokable]
        fn set_hours(self: Pin<&mut ProblemsModel>, hours: i32);

        /// Have every drive read its health again.
        #[qinvokable]
        fn check_drives(self: Pin<&mut ProblemsModel>);

        /// Set a group of duplicate apps aside (`on`), or bring every one back (`sig` "").
        #[qinvokable]
        fn ignore_dupe(self: Pin<&mut ProblemsModel>, sig: &QString, on: bool);

        /// Remove copy `id` of the duplicate apps group `sig`.
        #[qinvokable]
        fn remove_copy(self: Pin<&mut ProblemsModel>, sig: &QString, id: &QString);
    }

    impl cxx_qt::Threading for ProblemsModel {}
    impl cxx_qt::Initialize for ProblemsModel {}
}

use qobject::ProblemsModel;

pub struct ProblemsModelRust {
    state_json: QString,
    error: QString,
    busy: bool,
    core: ModelCore<ProblemsState>,
}

impl Default for ProblemsModelRust {
    fn default() -> Self {
        Self {
            state_json: QString::from("{}"),
            error: QString::default(),
            busy: false,
            core: ModelCore::new(ProblemsState::new),
        }
    }
}

impl PageModel for ProblemsModel {
    type Logic = ProblemsState;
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

    fn core(&self) -> &ModelCore<ProblemsState> {
        &self.rust().core
    }
    fn core_mut(self: Pin<&mut Self>) -> &mut ModelCore<ProblemsState> {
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

impl cxx_qt::Initialize for ProblemsModel {
    fn initialize(self: Pin<&mut Self>) {
        model_core::initialize(self);
    }
}

impl ProblemsModel {
    fn refresh(self: Pin<&mut Self>) {
        model_core::start(self, Op::Refresh);
    }

    fn copy_report(self: Pin<&mut Self>, id: &QString) {
        model_core::start(self, Op::Copy { id: id.to_string() });
    }

    fn open_report(self: Pin<&mut Self>, id: &QString) {
        model_core::start(self, Op::Open { id: id.to_string() });
    }

    fn dismiss(self: Pin<&mut Self>, id: &QString) {
        model_core::start(self, Op::Dismiss { id: id.to_string() });
    }

    fn hide(self: Pin<&mut Self>, key: &QString, on: bool) {
        let key = key.to_string();
        model_core::start(self, Op::Hide { key, on });
    }

    fn start_service(self: Pin<&mut Self>, unit: &QString, system: bool) {
        let unit = unit.to_string();
        model_core::start(self, Op::StartService { unit, system });
    }

    fn fix(self: Pin<&mut Self>, code: &QString) {
        let code = code.to_string();
        model_core::start(self, Op::Fix { code });
    }

    fn report_on(self: Pin<&mut Self>, code: &QString) {
        let code = code.to_string();
        model_core::start(self, Op::ReportOn { code });
    }

    fn ignore_dupe(self: Pin<&mut Self>, sig: &QString, on: bool) {
        model_core::start(
            self,
            Op::IgnoreDupe {
                sig: sig.to_string(),
                on,
            },
        );
    }

    fn remove_copy(self: Pin<&mut Self>, sig: &QString, id: &QString) {
        model_core::start(
            self,
            Op::RemoveCopy {
                sig: sig.to_string(),
                id: id.to_string(),
            },
        );
    }

    fn check_drives(self: Pin<&mut Self>) {
        model_core::start(self, Op::CheckDrives);
    }

    fn set_hours(self: Pin<&mut Self>, hours: i32) {
        model_core::start(
            self,
            Op::SetHours {
                hours: hours.max(1) as u32,
            },
        );
    }
}
