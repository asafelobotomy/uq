pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../services"
import "../overview"
import "../logic/switcher.js" as S
import "../logic/work.js" as Work

// The window switcher, on the focused monitor: every window, most recently used first.
// Alt+Tab opens it on the window used before and steps on; letting go of Alt picks (Hyprland's
// uq-switch:pick, or the key itself while this has the keyboard). The arrows, Tab and Shift+Tab
// step, Enter or Space picks, the Menu key picks and opens that window's menu, Esc or a click
// outside cancels. Alt+` is the same for the windows of the app in use only. The controller's home button opens it and leaves it open: the d-pad (arrow
// keys), A (Enter) and B (Esc) work as on a keyboard. The pointer moves the highlight; a click
// picks. Each card shows its window (overview/WindowShot.qml), or its app's icon with pictures off.
PanelWindow {
    id: root

    property bool open: false
    property var wins: []
    property int index: -1
    // Alt+`: only this app's windows (its class); "" for every window.
    property string app: ""
    // When it opened: the pointer that happens to rest on a card then doesn't move the highlight.
    property double openedAt: 0
    readonly property int count: wins.length
    readonly property real cardW: Math.round(Theme.fontSize * 18)
    readonly property real cardH: Math.round(Theme.fontSize * 15)
    readonly property real sw: screen ? screen.width : 1280
    readonly property int cols: Math.max(1, Math.min(count, Math.floor((sw * 0.8) / (cardW + Theme.gapIn))))

    // Gone at once when it closes: while a mapped layer drops the keyboard, Hyprland hands it
    // back to the window that had it before, which would undo the switch.
    visible: open
    screen: WindowList.screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-switcher"
    WlrLayershell.keyboardFocus: open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    function read() {
        return S.ofApp(S.order(WindowList.read()), root.app);
    }

    function show(how) {
        var keep = root.open ? root.wins[root.index] : null;
        // Alt+` with the switcher already up narrows it to the highlighted window's app.
        if (how === "app")
            root.app = String(keep ? keep.cls : root.open ? root.app : root.focusedClass());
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

    // The app in use: the class of the window used last.
    function focusedClass() {
        var first = S.order(WindowList.read())[0];
        return first && !first.minimised ? first.cls : "";
    }

    // The window that had the keyboard when it opened: it gets it back on a cancel.
    property string opener: ""
    function close() {
        if (root.open)
            InputBus.switchedAt = Date.now();
        root.open = false;
        root.app = "";
        InputBus.switching = false;
    }
    function cancel() {
        var was = root.open;
        root.close();
        if (was)
            InputBus.giveBack(root.opener);
    }

    function pick(thenMenu) {
        var w = root.index >= 0 ? root.wins[root.index] : null;
        root.close();
        console.log("uq-input: switch to " + (w ? w.title : "nothing") + " (" + root.index + " of " + root.count + ")");
        SwitchTo.window(w, thenMenu);
    }
    // The windows' pictures wait a moment: a quick Alt+Tab is gone before they would be ready.
    property bool pictures: false
    Timer {
        interval: 120
        running: root.open
        onTriggered: root.pictures = true
    }
    onOpenChanged: if (!open) pictures = false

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
            } else if (k === Qt.Key_QuoteLeft) {
                root.show("app");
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
                    pictures: root.pictures
                    onHoveredIn: if (Date.now() - root.openedAt > 300) root.index = index
                    onActivated: { root.index = index; root.pick(false); }
                }
            }
        }
    }
}
