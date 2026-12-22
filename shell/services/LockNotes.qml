import QtQuick
import Quickshell
import Quickshell.Io
import "../core"
import "../notif"
import "../logic/work.js" as Work
import "../logic/locknotes.js" as L

// Counts the notifications each app sends while the screen is locked, for the lock screen, when
// Settings says it may show them (`lockscreen.notifications`). See logic/locknotes.js.
Scope {
    id: root

    readonly property bool wanted: !!(Settings.values && Settings.values.lockscreen
        && Settings.values.lockscreen.notifications)
    readonly property bool counting: wanted && Bridge.locked
    property var counts: []
    property var seen: null

    // Counts start from nothing at each lock and are gone after it.
    onCountingChanged: {
        root.seen = Work.noteArrived(null, NotifBackend.latest, NotifBackend.count).seen;
        root.counts = [];
        file.setText("[]");
    }
    function check() {
        if (!root.counting)
            return;
        var r = Work.noteArrived(root.seen, NotifBackend.latest, NotifBackend.count);
        root.seen = r.seen;
        if (!r.fresh)
            return;
        root.counts = L.counted(root.counts, NotifBackend.latest ? NotifBackend.latest.appName : "");
        file.setText(JSON.stringify(root.counts));
    }
    Connections {
        target: NotifBackend
        function onLatestChanged() { Qt.callLater(root.check); }
        function onCountChanged() { Qt.callLater(root.check); }
    }

    // $XDG_RUNTIME_DIR is this user's alone (0700).
    FileView {
        id: file
        path: L.path(Quickshell.env("XDG_RUNTIME_DIR"))
        printErrors: false
        preload: false
        atomicWrites: true
    }
}
