pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../osk"
import "../logic/radial.js" as R
import "../logic/work.js" as Work

// uqRadial: a ring of shortcuts and pinned apps in the middle of the focused monitor. A
// controller's left-stick click opens it (uqpad: hold, point a stick, let go; or tap, aim, A),
// SUPER+` from the keyboard. Arrows, Tab and number keys aim, Enter or Space runs, Esc or a
// click outside closes; the pointer aims and a click runs. What is on it comes from uqpad
// (uqpad.toml `radial`, Settings › Controller › uqRadial); the item runs once the ring has
// gone, so whatever it opens gets the keyboard.
PanelWindow {
    id: root

    property bool open: false
    property int index: -1
    property double openedAt: 0
    // The window that had the keyboard: window items act on it, and it gets the keyboard back.
    property string opener: ""
    readonly property var items: fill(PadLink.radialItems.length > 0 ? PadLink.radialItems : R.FALLBACK)
    readonly property int count: items.length
    readonly property var current: index >= 0 && index < count ? items[index] : null
    readonly property real slotSize: Math.round(Theme.fontSize * 5.2)
    readonly property real ringR: Math.round(Math.max(slotSize * 2.1, slotSize * count / 4))

    // Gone at once when it closes (no fade out): a layer still mapped as what the item opens
    // takes the keyboard would hand it back to the window under the pointer as it goes.
    visible: open
    screen: {
        var m = Hyprland.focusedMonitor, list = Quickshell.screens;
        if (m)
            for (var i = 0; i < list.length; i++)
                if (list[i].name === m.name)
                    return list[i];
        return list.length > 0 ? list[0] : null;
    }
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-radial"
    WlrLayershell.keyboardFocus: open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    // Apps get their own name and icon from their desktop entry; one that is gone is left out.
    function fill(list) {
        var out = [];
        for (var i = 0; i < list.length; i++) {
            var it = list[i];
            if (it.kind === "app") {
                var id = String(it.arg);
                var d = DesktopEntries.byId(id) || DesktopEntries.byId(id.replace(/\.desktop$/, ""))
                    || DesktopEntries.byId(id + ".desktop");
                if (!d)
                    continue;
                it = Object.assign({}, it, { label: d.name || it.arg, icon: d.icon || "application-x-executable" });
            }
            out.push(it);
        }
        return out;
    }

    function show() {
        if (root.open || Bridge.locked)
            return;
        if (Surfaces.open !== "closed")
            Surfaces.close();
        root.opener = Hyprland.activeToplevel ? Work.normAddr(Hyprland.activeToplevel.address) : "";
        root.index = -1;
        root.openedAt = Date.now();
        root.open = true;
        InputBus.radialOpen = true;
        PadLink.send({ cmd: "radial", open: true });
        ring.forceActiveFocus();
        console.log("uq-input: radial open, " + root.count + " items");
    }
    function close() {
        if (!root.open)
            return;
        root.open = false;
        InputBus.radialOpen = false;
        PadLink.send({ cmd: "radial", open: false });
    }
    function cancel() {
        var was = root.open;
        root.close();
        if (was)
            InputBus.giveBack(root.opener);
    }

    // Close first, run 80 ms later: Hyprland's refocus as the layer goes comes before whatever
    // the item opens.
    property var pending: null
    function pick() {
        var it = root.current;
        var opener = root.opener;
        root.close();
        console.log("uq-input: radial pick " + (it ? it.id : "nothing"));
        if (!it) {
            InputBus.giveBack(opener);
            return;
        }
        if (it.kind === "window" || it.kind === "exec" || it.kind === "cmd")
            InputBus.giveBack(opener);
        root.pending = { item: it, address: opener };
        runSoon.restart();
    }
    Timer {
        id: runSoon
        interval: 80
        onTriggered: {
            var p = root.pending;
            root.pending = null;
            if (p)
                runner.run(p.item, p.address);
        }
    }
    RadialRun {
        id: runner
    }

    function aim(i) {
        if (i >= 0 && i < root.count)
            root.index = i;
    }

    Connections {
        target: InputBus
        function onRadial(how) {
            if (how === "toggle")
                root.open ? root.cancel() : root.show();
            else if (how === "open")
                root.show();
            else
                root.cancel();
        }
    }
    Connections {
        target: PadLink
        function onEvent(what, verb, dir) {
            if (what !== "radial")
                return;
            if (verb === "open")
                root.show();
            else if (verb === "close")
                root.cancel();
            else if (verb === "pick" && root.open)
                root.pick();
            else if (verb === "aim" && root.open)
                root.aim(R.indexAt(Number(dir), root.count));
            else if (verb === "step" && root.open)
                root.aim(R.step(root.index, root.count, dir === "next"));
        }
        function onConnectedChanged() {
            if (root.open)
                PadLink.send({ cmd: "radial", open: true });
        }
    }
    Connections {
        target: Bridge
        function onLockedChanged() { if (Bridge.locked) root.close(); }
    }

    // A dim veil; a click on it, outside the ring, closes.
    Rectangle {
        anchors.fill: parent
        color: Theme.seeThrough(Theme.bg, 0.45)
        opacity: ring.reveal
        MouseArea {
            anchors.fill: parent
            enabled: root.open
            onClicked: root.cancel()
        }
    }

    UqCard {
        id: ring
        objectName: "radialRing"
        shown: root.open
        origin: Item.Center
        anchors.centerIn: parent
        width: root.ringR * 2 + root.slotSize + Theme.gapOut * 2
        height: width
        radius: width / 2
        color: Theme.seeThrough(Theme.surface, 0.94)

        focus: root.open
        Keys.onPressed: function (ev) {
            var k = ev.key;
            var digit = R.indexOfDigit(ev.text, root.count);
            if (k === Qt.Key_Escape)
                root.cancel();
            else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space)
                root.pick();
            else if (k === Qt.Key_Right || k === Qt.Key_Down || k === Qt.Key_Tab)
                root.aim(R.step(root.index, root.count, true));
            else if (k === Qt.Key_Left || k === Qt.Key_Up || k === Qt.Key_Backtab)
                root.aim(R.step(root.index, root.count, false));
            else if (digit >= 0) {
                root.aim(digit);
                root.pick();
            } else
                return;
            ev.accepted = true;
        }

        // Pointer over the ring's face (not on a slot) aims at the slot that way.
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onPositionChanged: function (m) {
                if (Date.now() - root.openedAt < 250)
                    return;
                var p = R.pointAt(m.x - width / 2, m.y - height / 2, root.slotSize * 0.8);
                if (p.out)
                    root.aim(R.indexAt(p.angle, root.count));
            }
            onClicked: if (root.current) root.pick()
        }

        // A notch on the inner edge pointing at the aimed slot.
        Item {
            anchors.fill: parent
            visible: root.current !== null
            rotation: R.angleOf(root.index, root.count)
            Behavior on rotation {
                RotationAnimation { duration: Motion.fast; direction: RotationAnimation.Shortest }
            }
            Rectangle {
                width: Math.round(Theme.fontSize * 0.7)
                height: width
                radius: width / 2
                color: Theme.accent
                x: (parent.width - width) / 2
                y: parent.height / 2 - root.ringR + root.slotSize / 2 + Theme.gapIn
            }
        }

        Repeater {
            model: root.items
            delegate: RadialSlot {
                required property int index
                required property var modelData
                readonly property var at: R.slotXY(index, root.count, root.ringR)
                item: modelData
                width: root.slotSize
                height: root.slotSize
                x: ring.width / 2 + at.x - width / 2
                y: ring.height / 2 + at.y - height / 2
                selected: index === root.index
                onHoveredIn: if (Date.now() - root.openedAt > 250) root.index = index
                onActivated: { root.index = index; root.pick(); }
            }
        }

        // The middle: what the aimed slot does, and how to run it.
        Column {
            anchors.centerIn: parent
            width: (root.ringR - root.slotSize / 2) * 2 - Theme.gapOut * 2
            spacing: Theme.gapIn
            UqText {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                maximumLineCount: 2
                baseBold: true
                baseSize: Theme.fontSize + 2
                text: root.current ? root.current.label : "uqRadial"
            }
            UqText {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                color: Theme.textMuted
                baseSize: Math.max(1, Theme.fontSize - 1)
                text: PadLink.inUse ? "A runs · B closes" : "Enter runs · Esc closes"
            }
        }
    }
}
