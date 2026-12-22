pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import "../core"
import "../logic/screens.js" as S

// The brightness of the desktop monitors turned on in Settings › Displays, through
// `uqctl brightness` and ddcutil. A monitor takes about a tenth of a second for each change, so
// one command runs at a time and only the latest level of each is sent. Nothing runs at all while
// no monitor is turned on.
QtObject {
    id: root

    /// `[{id, label, output, bus, percent}]`.
    property var list: []
    readonly property var chosen: Settings.values && Settings.values.brightness ? Settings.values.brightness : ({})
    readonly property bool wanted: Array.isArray(chosen.screens) && chosen.screens.length > 0
    readonly property bool linked: chosen.linked !== false
    /// There is more than one level to set, so linking them means something.
    readonly property bool several: list.length + (Brightness.available ? 1 : 0) > 1

    /// The levels not sent yet, by id.
    property var pending: ({})
    property string buf: ""

    /// After a brightness key changed only monitors (the panel announces its own).
    signal changed(int percent)

    function set(id, percent) {
        const next = Object.assign({}, pending);
        next[id] = S.clamp(percent);
        pending = next;
        list = S.withPercent(list, id, percent);
        send.restart();
    }
    /// The linked slider: every screen at the same level.
    function setAll(percent) {
        for (const s of list)
            set(s.id, percent);
    }
    /// A brightness key.
    function step(dir) {
        const focused = Hyprland.focusedMonitor;
        const to = S.keyTargets(list, linked, Brightness.available, focused ? focused.name : "");
        if (to.panel)
            Brightness.step(dir);
        let shown = -1;
        for (const s of list) {
            if (to.ids.indexOf(s.id) < 0)
                continue;
            set(s.id, s.percent + dir * 5);
            if (shown < 0)
                shown = S.clamp(s.percent + dir * 5);
        }
        if (!to.panel && shown >= 0)
            changed(shown);
    }
    function refresh() {
        if (!wanted) {
            list = [];
            pending = {};
            return;
        }
        if (!finder.running) {
            buf = "";
            finder.running = true;
        }
    }
    function flush() {
        if (writer.running)
            return;
        const id = Object.keys(pending)[0];
        if (id === undefined)
            return;
        const next = Object.assign({}, pending);
        const percent = next[id];
        delete next[id];
        pending = next;
        const s = list.find(x => x.id === id);
        if (!s)
            return flush();
        writer.command = S.setArgs(s, percent);
        writer.running = true;
    }

    onWantedChanged: refresh()
    onChosenChanged: look.restart()
    Component.onCompleted: refresh()

    // A drag or a held key comes in bursts; the monitor gets the last level of each.
    property Timer send: Timer {
        interval: 80
        onTriggered: root.flush()
    }
    // A monitor that was just plugged in needs a moment before it answers.
    property Timer look: Timer {
        interval: 2500
        onTriggered: root.refresh()
    }
    property Connections screens: Connections {
        target: Quickshell
        function onScreensChanged() { look.restart(); }
    }
    property Process finder: Process {
        command: S.LIST
        stdout: SplitParser {
            onRead: data => root.buf += data
        }
        onExited: Qt.callLater(function () { root.list = root.wanted ? S.parse(root.buf) : []; })
    }
    property Process writer: Process {
        onExited: function (code) {
            if (code !== 0) {
                console.warn("uq[SHELL-002] a monitor didn't take its new brightness; looking for the monitors again");
                look.restart();
            }
            root.flush();
        }
    }
}
