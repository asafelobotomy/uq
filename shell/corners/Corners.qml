pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import "../core"
import "../input"
import "../services"
import "../logic/corners.js" as C

// Hot corners (Settings › Shell › Corners and lock screen; off until one is chosen): the pointer
// held in a corner of a screen for a moment does what was picked for it, once per visit. There is
// a window, two pixels square and never drawn, only in the corners that do something. Left alone
// while an app fills the screen, while a window is dragged and while locked.
Scope {
    id: root

    readonly property var chosen: Bridge.locked ? [] : C.active(Settings.values ? Settings.values.corners : null)

    function run(action) {
        switch (action) {
        case "overview": InputBus.overview(); break;
        case "desktop": Quickshell.execDetached(["hyprctl", "eval", "uq.show_desktop()"]); break;
        case "appmenu": InputBus.shortcut("appmenu"); break;
        case "lookseedo": InputBus.shortcut("lookseedo"); break;
        case "notifications": InputBus.shortcut("notif-centre"); break;
        case "quicksettings": InputBus.shortcut("quick-settings"); break;
        case "lock": InputBus.shortcut("lock"); break;
        case "screenoff":
            // A moment later, or the pointer still coming to rest would wake it again.
            screenOff.restart();
            break;
        }
    }
    Timer {
        id: screenOff
        interval: 600
        onTriggered: Bridge.call("Dispatch", ["dpms", { on: false }]).catch(function (e) {
            console.warn("uq[POWER-001] a corner's screen off: " + e);
        })
    }

    Variants {
        model: Quickshell.screens
        delegate: Scope {
            id: perScreen
            required property var modelData

            Variants {
                model: root.chosen
                delegate: PanelWindow {
                    id: win
                    required property var modelData
                    readonly property string corner: modelData.corner

                    screen: perScreen.modelData
                    color: "transparent"
                    implicitWidth: 2
                    implicitHeight: 2
                    anchors.top: corner.indexOf("top") === 0
                    anchors.bottom: corner.indexOf("bottom") === 0
                    anchors.left: corner.indexOf("_left") > 0
                    anchors.right: corner.indexOf("_right") > 0
                    exclusionMode: ExclusionMode.Ignore
                    WlrLayershell.layer: WlrLayer.Overlay
                    WlrLayershell.namespace: "uq-corner"
                    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

                    function free() {
                        var m = Hyprland.monitorFor(win.screen);
                        var ws = m && m.activeWorkspace ? m.activeWorkspace.id : 0;
                        var clients = Hyprland.toplevels.values.map(function (t) { return t.lastIpcObject; });
                        return !WindowDrag.active && !C.filled(clients, ws);
                    }

                    // uq-nav: a corner is a pointer gesture; every action has its own shortcut.
                    MouseArea {
                        id: area
                        anchors.fill: parent
                        hoverEnabled: true
                        acceptedButtons: Qt.NoButton
                    }
                    Timer {
                        // Starts anew on every visit, so one visit acts once.
                        running: area.containsMouse
                        interval: C.DWELL_MS
                        onTriggered: if (win.free()) root.run(win.modelData.action)
                    }
                }
            }
        }
    }
}
