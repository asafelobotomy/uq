pragma Singleton
import QtQuick

// Apps keeping the screen awake through the Inhibit portal (uqd's backend, inhibit.rs): a video
// player, a call, a presentation. While `apps` isn't empty, each bar's IdleInhibitor stays on,
// like Stay awake, so no idle stage runs. Read through the bridge (IdleInhibitors and the
// IdleInhibitorsChanged event). "" in `apps` is an app outside a sandbox. Pure QML, no
// Quickshell imports, so it loads under qmltestrunner.
QtObject {
    id: root

    property var apps: []
    readonly property bool held: apps.length > 0

    // Only the newest answer counts, so a slow reply can't overwrite a newer event.
    property int _serial: 0

    function take(data) {
        var a = data && data.apps;
        root.apps = Array.isArray(a) ? a.filter(x => typeof x === "string") : [];
    }

    function refresh() {
        var mine = ++root._serial;
        Bridge.call("IdleInhibitors", []).then(function (r) {
            if (mine === root._serial)
                root.take(r);
        }).catch(function () {});
    }

    property Connections bridgeConn: Connections {
        target: Bridge
        function onEvent(name, data) {
            if (name === "IdleInhibitorsChanged") {
                root._serial++;
                root.take(data);
            } else if (name === "UqdDown") {
                // uqd's holds went with it; a restarted uqd starts empty.
                root._serial++;
                root.apps = [];
            } else if (name === "UqdUp" || (name === "Hello" && data && data.uqd_up)) {
                root.refresh();
            }
        }
    }

    Component.onCompleted: {
        if (Bridge.uqdUp)
            root.refresh();
    }
}
