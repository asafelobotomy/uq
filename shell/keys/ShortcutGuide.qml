import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../input"
import "../overview"
import "../logic/failure.js" as F
import "../logic/work.js" as Work

// The shortcut guide (Super+/, or "keyboard shortcuts" in look=see>do_), on the focused monitor:
// every shortcut with the keys you have set, searchable. Esc clears the search, then closes; so do
// Super+/ and a click beside the card. Nothing is loaded while it is closed.
PanelWindow {
    id: root

    property bool open: false
    property var list: null
    property string problem: ""
    // The window that had the keyboard when it opened: it gets it back.
    property string opener: ""

    visible: open
    screen: WindowList.screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-shortcuts"
    WlrLayershell.keyboardFocus: open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    function show() {
        if (Surfaces.open !== "closed")
            Surfaces.close();
        root.opener = Hyprland.activeToplevel ? Work.normAddr(Hyprland.activeToplevel.address) : "";
        root.problem = "";
        root.open = true;
        console.log("uq-input: shortcut guide open");
        Bridge.call("ListBinds", []).then(function (v) {
            root.list = v;
        }).catch(function (e) {
            console.warn("uq[SHELL-001] reading the shortcuts failed: " + e);
            root.problem = F.failureText("Couldn't read the shortcuts", e);
        });
    }
    function close() {
        if (!root.open)
            return;
        root.open = false;
        InputBus.giveBack(root.opener);
    }

    Connections {
        target: InputBus
        function onShortcutGuide() {
            if (root.open)
                root.close();
            else
                root.show();
        }
        function onSwitcher(how) { if (how !== "pick" && how !== "cancel") root.open = false; }
        function onOverview() { root.open = false; }
    }
    Connections {
        target: Bridge
        function onLockedChanged() { if (Bridge.locked) root.open = false; }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.seeThrough(Theme.bg, 0.6)
    }
    MouseArea {
        anchors.fill: parent
        onClicked: root.close()
    }
    Loader {
        anchors.centerIn: parent
        active: root.open
        sourceComponent: GuideBoard {
            shown: true
            list: root.list
            problem: root.problem
            roomW: root.width
            roomH: root.height
            onClosed: root.close()
            onChange: {
                root.open = false;
                Quickshell.execDetached(["uqctl", "settings", "keybinds"]);
            }
        }
    }
}
