pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../services"
import "../logic/switcher.js" as S
import "../logic/work.js" as Work

// The window switcher, on the focused monitor: every window, most recently used first.
// Alt+Tab opens it on the window used before and steps on; letting go of Alt picks (Hyprland's
// uq-switch:pick, or the key itself while this has the keyboard). The arrows, Tab and Shift+Tab
// step, Enter or Space picks, the Menu key picks and opens that window's menu, Esc or a click
// outside cancels. The controller's home button opens it and leaves it open: the d-pad (arrow
// keys), A (Enter) and B (Esc) work as on a keyboard. The pointer moves the highlight; a click
// picks.
PanelWindow {
    id: root

    property bool open: false
    property var wins: []
    property int index: -1
    // When it opened: the pointer that happens to rest on a card then doesn't move the highlight.
    property double openedAt: 0
    readonly property int count: wins.length
    readonly property real cardW: Math.round(Theme.fontSize * 15)
    readonly property real cardH: Math.round(Theme.fontSize * 10.5)
    readonly property real sw: screen ? screen.width : 1280
    readonly property int cols: Math.max(1, Math.min(count, Math.floor((sw * 0.8) / (cardW + Theme.gapIn))))

    // Gone at once when it closes: while a mapped layer drops the keyboard, Hyprland hands it
    // back to the window that had it before, which would undo the switch.
    visible: open
    screen: screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-switcher"
    WlrLayershell.keyboardFocus: open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    function screenFor(monitor) {
        var list = Quickshell.screens;
        if (monitor)
            for (var i = 0; i < list.length; i++)
                if (list[i].name === monitor.name)
                    return list[i];
        return list.length > 0 ? list[0] : null;
    }

    function iconFor(cls) {
        var d = cls ? DesktopEntries.heuristicLookup(cls) : null;
        var name = d && d.icon ? d.icon : (cls ? cls.toLowerCase() : "");
        return (name && Quickshell.iconPath(name, true)) || Quickshell.iconPath("application-x-executable", true);
    }

    function read() {
        var out = [], vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++) {
            var t = vals[i], o = t.lastIpcObject || ({});
            var wsName = t.workspace ? String(t.workspace.name) : "";
            var cls = o["class"] ? String(o["class"]) : "";
            out.push({
                address: Work.normAddr(t.address),
                title: t.title || "",
                cls: cls,
                ws: t.workspace ? t.workspace.id : 0,
                wsName: wsName,
                history: typeof o.focusHistoryID === "number" ? o.focusHistoryID : -1,
                minimised: wsName === "special:minimized",
                icon: iconFor(cls)
            });
        }
        return S.order(out);
    }

    function show(how) {
        var keep = root.open ? root.wins[root.index] : null;
        root.wins = root.read();
        if (!root.open) {
            if (Surfaces.open !== "closed")
                Surfaces.close();
            root.index = S.start(root.count, how === "prev");
            root.openedAt = Date.now();
            root.opener = Hyprland.activeToplevel ? Work.normAddr(Hyprland.activeToplevel.address) : "";
            root.open = true;
            InputBus.switching = true;
            card.forceActiveFocus();
            HyprRefresh.request();
            console.log("uq-input: switcher open, " + root.count + " windows, on " + root.index);
        } else {
            var at = keep ? root.wins.findIndex(function (w) { return w.address === keep.address; }) : -1;
            root.index = S.step(at, root.count, how === "prev" ? "prev" : "next");
        }
    }

    // The window that had the keyboard when it opened: it gets it back on a cancel.
    property string opener: ""
    function close() {
        root.open = false;
        InputBus.switching = false;
    }
    function cancel() {
        var was = root.open;
        root.close();
        if (was)
            InputBus.giveBack(root.opener);
    }

    // The switch waits for the switcher to be gone (see visible), so Hyprland's own refocus
    // as the layer goes comes first and the window picked has the last word.
    property var pending: null
    property bool pendingMenu: false
    function pick(thenMenu) {
        var w = root.index >= 0 ? root.wins[root.index] : null;
        root.close();
        console.log("uq-input: switch to " + (w ? w.title : "nothing") + " (" + root.index + " of " + root.count + ")");
        root.pending = w;
        root.pendingMenu = thenMenu;
        if (w)
            switchSoon.restart();
    }
    Timer {
        id: switchSoon
        interval: 80
        onTriggered: {
            var w = root.pending, thenMenu = root.pendingMenu;
            root.pending = null;
            if (!w)
                return;
            var call = w.minimised
                ? ["restore", { address: w.address, to_ws: Hyprland.focusedWorkspace ? Hyprland.focusedWorkspace.id : 1 }]
                : ["focus_window", { address: w.address, keep_pointer: true }];
            Bridge.call("Dispatch", call).then(function () {
                if (thenMenu)
                    menuSoon.restart();
            }).catch(function (e) { console.warn("uq[WIN-001] switch to a window: " + e); });
        }
    }

    Timer {
        id: menuSoon
        interval: 120
        onTriggered: InputBus.windowMenu()
    }

    Connections {
        target: InputBus
        function onSwitcher(how) {
            if (how === "pick") {
                if (root.open)
                    root.pick(false);
            } else if (how === "cancel") {
                root.cancel();
            } else if (how === "toggle") {
                if (root.open)
                    root.close();
                else
                    root.show("next");
            } else {
                var opening = !root.open;
                root.show(how);
                // Alt came up before the shortcut arrived: a quick Alt+Tab switches at once.
                if (opening && S.altAlreadyUp(Date.now(), InputBus.altUpAt, InputBus.altUpGrace)) {
                    InputBus.altUpAt = 0;
                    root.pick(false);
                }
            }
        }
    }
    // Fresh focus history once Hyprland has answered: the order may have been a moment stale.
    Connections {
        target: HyprRefresh
        enabled: root.open
        function onSettled() {
            var keep = root.wins[root.index];
            root.wins = root.read();
            var at = keep ? root.wins.findIndex(function (w) { return w.address === keep.address; }) : -1;
            root.index = at >= 0 ? at : Math.min(root.index, root.count - 1);
        }
    }
    Connections {
        target: Bridge
        function onLockedChanged() { if (Bridge.locked) root.close(); }
    }

    // A click anywhere outside the card cancels.
    MouseArea {
        anchors.fill: parent
        enabled: root.open
        onClicked: root.cancel()
    }

    UqCard {
        id: card
        objectName: "switcherCard"
        shown: root.open
        anchors.centerIn: parent
        width: grid.width + Theme.gapOut * 2
        height: grid.height + Theme.gapOut * 2

        focus: root.open
        Keys.onPressed: function (ev) {
            var k = ev.key, how = "";
            if (k === Qt.Key_Escape) {
                root.cancel();
            } else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space) {
                root.pick(false);
            } else if (k === Qt.Key_Menu || (k === Qt.Key_F10 && (ev.modifiers & Qt.ShiftModifier))) {
                root.pick(true);
            } else if (k === Qt.Key_Backtab || (k === Qt.Key_Tab && (ev.modifiers & Qt.ShiftModifier))) {
                how = "prev";
            } else if (k === Qt.Key_Tab) {
                how = "next";
            } else if (k === Qt.Key_Left) {
                how = "left";
            } else if (k === Qt.Key_Right) {
                how = "right";
            } else if (k === Qt.Key_Up) {
                how = "up";
            } else if (k === Qt.Key_Down) {
                how = "down";
            } else {
                return;
            }
            if (how !== "")
                root.index = S.step(root.index, root.count, how, root.cols);
            ev.accepted = true;
        }
        Keys.onReleased: function (ev) {
            if (ev.key === Qt.Key_Alt && root.open)
                root.pick(false);
        }

        // Swallow clicks on the card's own padding.
        MouseArea { anchors.fill: parent }

        UqText {
            visible: root.count === 0
            anchors.centerIn: parent
            text: "No windows open"
        }

        Grid {
            id: grid
            objectName: "switcherGrid"
            x: Theme.gapOut
            y: Theme.gapOut
            columns: root.cols
            spacing: Theme.gapIn
            width: root.count === 0 ? root.cardW : implicitWidth
            height: root.count === 0 ? Theme.fontSize * 3 : implicitHeight

            Repeater {
                model: root.wins
                delegate: SwitcherCard {
                    required property int index
                    required property var modelData
                    win: modelData
                    width: root.cardW
                    height: root.cardH
                    selected: index === root.index
                    onHoveredIn: if (Date.now() - root.openedAt > 300) root.index = index
                    onActivated: { root.index = index; root.pick(false); }
                }
            }
        }
    }
}
