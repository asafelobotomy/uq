pragma Singleton
import QtQuick
import "../logic/backoff.js" as Backoff

// Mirrors uqd settings (GetSettings) plus launch counts. Refreshes on UqdUp / SettingsChanged.
// A failed first GetSettings (uqd still starting) retries with backoff until one succeeds.
QtObject {
    id: root

    property var values: ({})
    // True once settings have been read from uqd; pin edits must wait for it.
    property bool loaded: false
    property var launchCounts: ({})
    property int loadAttempt: 0
    // ui.reduce_motion: skip the shell's fades and crossfades (Hyprland's animations are turned
    // off by uqd in generated.lua). False until uqd says otherwise.
    readonly property bool reduceMotion: !!(values && values.ui && values.ui.reduce_motion === true)

    function refresh() {
        Bridge.call("GetSettings", []).then(function (s) {
            if (s && typeof s === "object") {
                root.values = s;
                root.loaded = true;
                root.loadAttempt = 0;
                root.loadRetry.stop();
            }
        }).catch(function (e) {
            if (root.loaded)
                return;
            if (root.loadAttempt === 0)
                console.warn("uq[SHELL-001] settings: " + e + "; trying again");
            root.loadRetry.interval = Backoff.next(root.loadAttempt);
            root.loadAttempt++;
            root.loadRetry.restart();
        });
        Bridge.call("GetLaunchCounts", []).then(function (c) {
            if (c && typeof c === "object")
                root.launchCounts = c;
        }).catch(function () {});
    }

    property Timer loadRetry: Timer {
        onTriggered: root.refresh()
    }

    property Connections conn: Connections {
        target: Bridge
        function onSettingsChanged(s) {
            if (s && typeof s === "object") {
                root.values = s;
                root.loaded = true;
                root.loadAttempt = 0;
                root.loadRetry.stop();
            }
        }
        function onEvent(name, data) {
            if (name === "UqdUp")
                root.refresh();
            else if (name === "SectionChanged")
                root.refresh();
            else if (name === "LaunchCountsChanged" && data && typeof data === "object")
                root.launchCounts = data;
            else if (name === "Hello" && data && data.uqd_up)
                root.refresh();
        }
    }
}
