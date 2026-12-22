pragma Singleton
import QtQuick
import "../logic/timers.js" as T

// Timers and alarms, which uqd keeps (timers.rs): the list from ListTimers and TimersChanged, and
// a clock that ticks each second only while something counts down in view. timers/RingCard.qml
// rings; the clock's popup, look=see>do_ and `uqctl timer` set them. No Quickshell imports, so
// it loads under qmltestrunner.
QtObject {
    id: root

    property var all: []
    readonly property var ringing: T.ringing(all)
    readonly property var soonest: T.soonest(all)
    /// Unix seconds, moving while a timer runs.
    property real now: Date.now() / 1000

    // Only the newest answer counts, so a slow reply can't overwrite a newer event.
    property int _serial: 0

    function take(data) {
        root._serial++;
        root.now = Date.now() / 1000;
        root.all = T.list(data);
    }
    function refresh() {
        var mine = ++root._serial;
        Bridge.call("ListTimers", []).then(function (r) {
            if (mine === root._serial)
                root.take(r);
        }).catch(function () {});
    }
    /// Set one from text ("timer 10 min tea"); the promise fails with what was wrong.
    function add(text) {
        return Bridge.call("AddTimer", [T.request(text)]);
    }
    /// `remove`, `toggle`, `stop` or `snooze`.
    function change(id, what) {
        Bridge.call("ChangeTimer", [id, what]).catch(function (e) {
            console.warn("uq[SHELL-001] changing a timer: " + e);
            root.refresh();
        });
    }

    property Timer tick: Timer {
        interval: 1000
        repeat: true
        running: root.soonest !== null && !Bridge.locked
        triggeredOnStart: true
        onTriggered: root.now = Date.now() / 1000
    }

    property Connections bridgeConn: Connections {
        target: Bridge
        function onEvent(name, data) {
            if (name === "TimersChanged")
                root.take(data);
            else if (name === "UqdUp" || (name === "Hello" && data && data.uqd_up))
                root.refresh();
        }
    }

    Component.onCompleted: {
        if (Bridge.uqdUp)
            root.refresh();
    }
}
