pragma Singleton
import QtQuick
import "../logic/radial.js" as R

// The shell's line to uqpad (the controller daemon, which also types for the on-screen
// keyboard). Pure QML so it loads under qmltestrunner; the socket lives in PadLinkIo.qml, which
// shell.qml instantiates once and which sets `writer`.
QtObject {
    id: root

    // function(line) set by PadLinkIo while connected, else null.
    property var writer: null
    readonly property bool connected: writer !== null
    // What uqpad last said about itself.
    property bool paused: false
    property string why: ""         // "" | "off" | "you" | "game"
    property string game: ""
    property var pads: []
    // uqRadial's ring as uqpad last sent it ({ id, kind, arg, label, icon }), checked.
    property var radialItems: []
    // A controller was used in the last two minutes (uqpad says so at most every 20 s, games
    // included): each bar's IdleInhibitor holds the screen awake meanwhile.
    property bool inUse: false
    property Timer useTimer: Timer {
        interval: 120000
        onTriggered: root.inUse = false
    }

    // An event from uqpad: `what` is "osk", "bar", "shell", "guide" or "radial", `verb` its "do",
    // and `dir` a direction, "on" or "off" (the keyboard's Shift), a surface's name (shell), an
    // angle or "next"/"prev" (radial), or "".
    signal event(string what, string verb, string dir)
    // Controller control was paused or resumed (not sent for the first state after connecting).
    signal pauseChanged()

    property bool _first: true

    // The panels that are open and can be walked (PanelWalker), the newest last: the d-pad's
    // steps go to that one, and uqpad is told while there is any.
    property var panels: []
    function openPanel(w) {
        if (panels.indexOf(w) >= 0)
            return;
        panels = panels.concat([w]);
        if (panels.length === 1)
            send({ cmd: "panel", open: true });
    }
    function closePanel(w) {
        if (panels.indexOf(w) < 0)
            return;
        panels = panels.filter(function (p) { return p !== w; });
        if (panels.length === 0)
            send({ cmd: "panel", open: false });
    }

    function send(obj) {
        if (writer === null)
            return false;
        writer(JSON.stringify(obj));
        return true;
    }

    function feed(line) {
        var m;
        try {
            m = JSON.parse(line);
        } catch (e) {
            return;
        }
        if (!m || typeof m !== "object")
            return;
        if (m.ev === "state" || (m.ok === true && m.pads !== undefined)) {
            var was = root.paused;
            root.paused = m.paused === true;
            root.why = typeof m.why === "string" ? m.why : "";
            root.game = typeof m.game === "string" ? m.game : "";
            root.pads = Array.isArray(m.pads) ? m.pads : [];
            if (!root._first && was !== root.paused)
                root.pauseChanged();
            root._first = false;
        } else if (m.ev === "panel") {
            if (m["do"] === "nav" && root.panels.length > 0)
                root.panels[root.panels.length - 1].nav(String(m.dir || ""));
        } else if (m.ev === "activity") {
            root.inUse = true;
            root.useTimer.restart();
        } else if (m.ev === "radial" && m["do"] === "items") {
            root.radialItems = R.clean(m.items);
        } else if (m.ev === "osk" || m.ev === "bar" || m.ev === "shell" || m.ev === "guide" || m.ev === "radial") {
            root.event(m.ev, String(m["do"] || ""), String(m.dir || ""));
        }
    }

    function linkUp() {
        root._first = true;
        send({ cmd: "watch" });
        if (root.panels.length > 0)
            send({ cmd: "panel", open: true });
    }
    function linkDown() {
        root.writer = null;
        root.inUse = false;
    }
}
