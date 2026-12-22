//! Event sounds desktop-wide: after a `sounds.*` change (and once per live session, with the
//! theme), write the `uq-custom` sound theme and point GTK (gsettings) and KDE (`kdeglobals`) at
//! it, so other apps play the pack and the hand-picked sounds too. `kdeglobals` is another app's
//! file: with Appearance's "Theme other apps" off it is left alone, like the rest of its keys.
//! Every step is best effort.

use crate::service::Desktop;
use uq_core::sound;

impl Desktop {
    /// The microphone's noise filter follows `sounds.clear_voice`.
    pub(crate) fn sync_clear_voice(&self) {
        let on = self.state.settings.sounds.clear_voice;
        if let Err(e) = self.sys.clear_voice(on) {
            tracing::warn!("[SOUND-003] {e}");
        }
    }

    /// After a `sounds.*` change; `old` is what it was before.
    pub(crate) fn sounds_changed(&self, old: &sound::SoundSettings) {
        self.sync_sounds();
        if old.clear_voice != self.state.settings.sounds.clear_voice {
            self.sync_clear_voice();
        }
    }

    pub(crate) fn sync_sounds(&self) {
        let s = &self.state.settings.sounds;
        if let Err(e) = sound::write_custom_theme(&self.paths.startup, s) {
            tracing::warn!("[SOUND-001] writing the uq-custom sound theme: {e}");
        }
        for [schema, key, value] in sound::gsettings_commands(s) {
            if let Err(e) = self.sys.set(&schema, &key, &value) {
                tracing::warn!("[SOUND-001] {e}");
                break;
            }
        }
        if !self.state.settings.appearance.theme_apps {
            return;
        }
        let kde = uq_core::kdeglobals::conf_path(&self.paths);
        if let Err(e) = sound::sync_kdeglobals(&kde, s) {
            tracing::warn!("[SOUND-001] kdeglobals: {e}");
        }
    }
}
