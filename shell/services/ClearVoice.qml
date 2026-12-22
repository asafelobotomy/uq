pragma Singleton
import QtQuick
import Quickshell.Io
import "../core"

// Clear voice: background noise taken out of the microphone by uq-clear-voice.service, which uqd
// starts and stops with the `sounds.clear_voice` setting. `ready` is whether the noise filter
// (noise-suppression-for-voice) is installed; without it the switch isn't offered.
QtObject {
    id: root

    property bool ready: false
    readonly property bool on: !!(Settings.values && Settings.values.sounds && Settings.values.sounds.clear_voice)

    function set(v) {
        return Bridge.call("SetSetting", ["sounds.clear_voice", v === true]);
    }
    /// Looks for the filter again: it may have been installed since.
    function look() {
        probe.running = true;
    }

    property Process probe: Process {
        command: ["test", "-e", "/usr/lib/ladspa/librnnoise_ladspa.so"]
        running: true
        onExited: function (code) { root.ready = code === 0; }
    }
}
