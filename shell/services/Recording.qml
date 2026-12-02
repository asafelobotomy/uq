pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../logic/record.js" as R

// Whether a screen recording is running, read from the state file `uq-record` keeps
// ($XDG_RUNTIME_DIR/uq-record.state, see logic/record.js), so a restarted shell still shows it.
// `uq-record` also calls `qs ipc call recording changed` (screenshot/AreaPicker.qml) when it starts
// and stops, which re-reads it at once. The Status island shows the time and a stop button.
Singleton {
    id: root

    property var state: null        // R.parse() of the file, or null
    property real now: Date.now()
    readonly property bool active: state !== null
    readonly property real elapsedMs: active ? Math.max(0, now - state.started) : 0

    function reload() {
        stateFile.reload();
    }
    // Ends the recording; uq-record then shows the preview card.
    function stop() {
        Quickshell.execDetached(["uq-record", "stop"]);
    }

    property FileView stateFile: FileView {
        path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/uq-record.state"
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: {
            root.state = R.parse(text());
            root.now = Date.now();
        }
        onLoadFailed: root.state = null
    }

    property Timer tick: Timer {
        interval: 1000
        repeat: true
        running: root.active
        onTriggered: root.now = Date.now()
    }
}
