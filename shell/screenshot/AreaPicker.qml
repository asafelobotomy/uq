pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "../core"
import "../services"
import "../logic/areapick.js" as A

// The area picker the shell draws for screenshots (Print) and recordings (Shift+Print), in place
// of slurp: a dimmed layer on every screen. Drag out an area, or move over a window (it lights
// up) and click to take just that window; Enter or Screen takes the whole screen, Esc or Cancel
// closes it. The selection shows its size. The hint and buttons sit at the bottom. For a recording, Sound adds what the computer plays.
//   qs ipc -p /usr/share/uq/shell call areapick open <shot|record>
// answers "ok" when the picker is up (the caller then leaves the rest to it) and "ignored" while
// locked. The finished pick runs `uq-screenshot area|screen …` or `uq-record start …` (see
// logic/areapick.js), once the picker is off the screen so it isn't in the capture.
Scope {
    id: root

    property string purpose: ""        // "shot" or "record" while open, "" when closed
    property bool sound: false         // a recording takes the computer's sound (kept per session)
    property var wins: []              // A.visibleWindows(), topmost first
    property var hover: null           // the window under the pointer, while not dragging
    property var pointerScreen: null   // the screen the pointer was last on
    property var pending: null         // the command to run once the picker is gone
    readonly property bool active: purpose !== ""
    // The picker came up: the last capture's preview card gets out of the way (shell.qml).
    signal opened()

    function open(p) {
        if (Bridge.locked || !A.validPurpose(p))
            return false;
        if (!root.active) {
            root.wins = [];
            root.hover = null;
            lister.running = true;
        }
        root.purpose = p;
        root.opened();
        return true;
    }
    function cancel() {
        root.purpose = "";
        root.hover = null;
    }
    function finish(pick) {
        var cmd = A.command(root.purpose, pick, root.sound);
        root.cancel();
        if (cmd === null)
            return;
        root.pending = cmd;
        runLater.restart();
    }

    IpcHandler {
        target: "areapick"

        function open(purpose: string): string {
            return root.open(purpose) ? "ok" : "ignored";
        }
        function cancel(): string {
            root.cancel();
            return "ok";
        }
    }

    // `uq-record` says when a recording starts or ends; the Status island reads it from Recording.
    IpcHandler {
        target: "recording"

        function changed(): string {
            Recording.reload();
            return "ok";
        }
    }

    Connections {
        target: Bridge
        function onLockedChanged() {
            if (Bridge.locked)
                root.cancel();
        }
    }

    // The windows on show, read once when the picker opens.
    Process {
        id: lister
        command: ["sh", "-c", "printf '{\"c\":%s,\"m\":%s}' \"$(hyprctl clients -j)\" \"$(hyprctl monitors -j)\""]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var o = JSON.parse(text);
                    root.wins = A.visibleWindows(o.c, o.m);
                } catch (e) {
                    root.wins = [];
                }
            }
        }
    }

    // Hyprland's layer fade is off for this layer (base.lua), but give the compositor a couple of
    // frames to drop it before grim or the recorder starts.
    Timer {
        id: runLater
        interval: 120
        onTriggered: {
            if (root.pending !== null)
                Quickshell.execDetached(root.pending);
            root.pending = null;
        }
    }

    component PickButton: Rectangle {
        id: b
        property string label: ""
        property bool on: false
        signal activated()

        implicitHeight: 28
        implicitWidth: bText.implicitWidth + Theme.gapIn * 5
        radius: Theme.radiusControl
        color: on ? Theme.accent : (bMouse.containsMouse ? Theme.surfaceAlt : "transparent")
        Behavior on color { ColorAnimation { duration: Motion.fast } }
        border.color: on ? Theme.accent : Theme.border
        border.width: 1
        Accessible.role: Accessible.Button
        Accessible.name: b.label
        Accessible.checked: b.on
        Accessible.onPressAction: b.activated()

        UqText {
            id: bText
            anchors.centerIn: parent
            text: b.label
            color: b.on ? Theme.accentText : Theme.text
        }
        MouseArea {
            id: bMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: b.activated()
        }
    }

    Variants {
        model: Quickshell.screens

        delegate: PanelWindow {
            id: win

            required property var modelData
            // This screen in layout coordinates.
            readonly property var bounds: ({ x: modelData.x, y: modelData.y, w: width, h: height })
            property bool dragging: false
            property real x0: 0
            property real y0: 0
            property var sel: null     // the dragged rectangle (layout coordinates)
            // What is lit: the drag, else the window under the pointer (cut to this screen).
            readonly property var lit: sel !== null ? sel : (root.hover ? A.clip(root.hover, bounds) : null)

            function local(r) {
                return r ? { x: r.x - bounds.x, y: r.y - bounds.y, w: r.w, h: r.h } : null;
            }
            function takeScreen() {
                root.finish({ kind: "screen", output: win.modelData.name });
            }

            screen: modelData
            visible: root.active
            color: "transparent"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.namespace: "uq-areapick"
            WlrLayershell.keyboardFocus: root.active ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
            exclusionMode: ExclusionMode.Ignore
            anchors { top: true; bottom: true; left: true; right: true }

            onVisibleChanged: {
                win.sel = null;
                win.dragging = false;
                if (visible)
                    Qt.callLater(keys.forceActiveFocus);
            }

            Item {
                id: keys
                anchors.fill: parent
                focus: true
                Accessible.role: Accessible.Pane
                Accessible.name: A.hint(root.purpose)
                Keys.onEscapePressed: root.cancel()
                // Enter takes the screen the pointer is on (keyboard focus may be on another).
                Keys.onReturnPressed: root.finish({ kind: "screen", output: (root.pointerScreen || win.modelData).name })
                Keys.onEnterPressed: root.finish({ kind: "screen", output: (root.pointerScreen || win.modelData).name })

                // The dim around what is lit (all of the screen when nothing is).
                readonly property var hole: win.local(win.lit)
                Repeater {
                    model: 4
                    delegate: Rectangle {
                        required property int index
                        readonly property var h: keys.hole
                        color: Qt.rgba(0, 0, 0, 0.45)
                        x: !h ? 0 : (index === 3 ? h.x + h.w : 0)
                        y: !h ? 0 : (index === 0 ? 0 : (index === 1 ? h.y + h.h : h.y))
                        width: !h ? (index === 0 ? win.width : 0)
                            : (index < 2 ? win.width : (index === 2 ? h.x : win.width - h.x - h.w))
                        height: !h ? (index === 0 ? win.height : 0)
                            : (index === 0 ? h.y : (index === 1 ? win.height - h.y - h.h : h.h))
                    }
                }
                Rectangle {
                    visible: keys.hole !== null
                    x: keys.hole ? keys.hole.x - 2 : 0
                    y: keys.hole ? keys.hole.y - 2 : 0
                    width: keys.hole ? keys.hole.w + 4 : 0
                    height: keys.hole ? keys.hole.h + 4 : 0
                    color: "transparent"
                    border.color: Theme.accent
                    border.width: 2
                    radius: 2
                }
                // The size, under the selection (or inside it at the bottom of the screen).
                Rectangle {
                    visible: keys.hole !== null
                    readonly property real below: keys.hole ? keys.hole.y + keys.hole.h + 8 : 0
                    x: keys.hole ? Math.max(4, Math.min(win.width - width - 4, keys.hole.x)) : 0
                    y: below + height < win.height ? below : Math.max(4, below - height - 16)
                    width: sizeText.implicitWidth + Theme.gapIn * 3
                    height: sizeText.implicitHeight + Theme.gapIn
                    radius: Theme.radiusControl
                    color: Theme.surface
                    UqText {
                        id: sizeText
                        anchors.centerIn: parent
                        text: A.sizeLabel(win.lit)
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.CrossCursor
                    onPositionChanged: function (m) {
                        var gx = m.x + win.bounds.x, gy = m.y + win.bounds.y;
                        root.pointerScreen = win.modelData;
                        if (win.dragging) {
                            var r = A.rectFrom(win.x0, win.y0, gx, gy);
                            win.sel = A.isDrag(r) ? A.clip(r, win.bounds) : null;
                        } else {
                            root.hover = A.windowAt(root.wins, gx, gy);
                        }
                    }
                    onPressed: function (m) {
                        win.x0 = m.x + win.bounds.x;
                        win.y0 = m.y + win.bounds.y;
                        win.dragging = true;
                        root.hover = null;
                    }
                    onReleased: function (m) {
                        var gx = m.x + win.bounds.x, gy = m.y + win.bounds.y;
                        var r = A.rectFrom(win.x0, win.y0, gx, gy);
                        win.dragging = false;
                        if (A.isDrag(r)) {
                            root.finish({ kind: "area", rect: A.clip(r, win.bounds) });
                            return;
                        }
                        var w = A.windowAt(root.wins, gx, gy);
                        if (w !== null)
                            root.finish({ kind: "window", rect: A.clip(w, win.bounds) });
                        else
                            win.takeScreen();
                    }
                }

                // The hint and the buttons, near the bottom of each screen (clear of the bar).
                Rectangle {
                    id: bar
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Theme.gapOut * 4
                    width: barRow.implicitWidth + Theme.gapOut * 2
                    height: barRow.implicitHeight + Theme.gapIn * 3
                    radius: Theme.radius
                    color: Theme.surface
                    border.color: Theme.border
                    border.width: Theme.borderWidth

                    RowLayout {
                        id: barRow
                        anchors.centerIn: parent
                        spacing: Theme.gapIn * 2
                        UqText {
                            text: A.hint(root.purpose)
                        }
                        PickButton {
                            label: "Screen"
                            onActivated: win.takeScreen()
                        }
                        PickButton {
                            visible: root.purpose === "record"
                            label: root.sound ? "Sound on" : "Sound off"
                            on: root.sound
                            onActivated: root.sound = !root.sound
                        }
                        PickButton {
                            label: "Cancel"
                            onActivated: root.cancel()
                        }
                    }
                }
            }
        }
    }
}
