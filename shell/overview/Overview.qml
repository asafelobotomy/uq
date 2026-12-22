import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../input"
import "../logic/work.js" as Work

// The overview (Super+Tab), on the focused monitor: every workspace and pictures of the windows on
// it. A click or Enter goes to a window or a workspace; the arrows and Tab step; typing keeps the
// windows that match. Dragging a window onto another card, or Ctrl and a number, moves it there;
// Ctrl+W, a middle click or its × closes it; the Menu key opens its menu. Esc clears the search,
// then closes; so do Super+Tab and a click beside the cards. Nothing is loaded while it is closed.
PanelWindow {
    id: root

    property bool open: false
    // The window that had the keyboard when it opened: it gets it back on a cancel.
    property string opener: ""

    // Gone at once when it closes, as in the switcher (input/Switcher.qml says why).
    visible: open
    screen: WindowList.screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-overview"
    WlrLayershell.keyboardFocus: open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    function show() {
        if (Surfaces.open !== "closed")
            Surfaces.close();
        root.opener = Hyprland.activeToplevel ? Work.normAddr(Hyprland.activeToplevel.address) : "";
        root.open = true;
        console.log("uq-input: overview open");
    }
    function cancel() {
        if (!root.open)
            return;
        root.open = false;
        InputBus.giveBack(root.opener);
    }

    Connections {
        target: InputBus
        function onOverview() {
            if (root.open)
                root.cancel();
            else
                root.show();
        }
        function onSwitcher(how) { if (how !== "pick" && how !== "cancel") root.open = false; }
    }
    Connections {
        target: Bridge
        function onLockedChanged() { if (Bridge.locked) root.open = false; }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.seeThrough(Theme.bg, 0.82)
    }
    Loader {
        anchors.fill: parent
        active: root.open
        sourceComponent: Board {
            opacity: 0
            Component.onCompleted: opacity = 1
            Behavior on opacity { NumberAnimation { duration: Motion.fast; easing.type: Motion.easing } }
            onCancelled: root.cancel()
            onGoWindow: function (win, menu) {
                root.open = false;
                console.log("uq-input: overview goes to " + win.title);
                SwitchTo.window(win, menu);
            }
            onGoSpace: function (id) {
                root.open = false;
                console.log("uq-input: overview goes to workspace " + id);
                SwitchTo.workspace(id);
            }
        }
    }
}
