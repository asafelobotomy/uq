import QtQuick
import Quickshell.Hyprland
import "../core"
import "../input"
import "../logic/osk.js" as K
import "../logic/padwalk.js" as W
import "../logic/work.js" as Work

// The walk along one bar, by controller (a tap of Select) or keyboard (SUPER+B): the pointer goes
// to the first thing on the bar, left and right step to the next (uqpad moves the real pointer
// there, so the item lights up as under a mouse and a click is a real click). One per bar; only
// the bar on the focused monitor answers. A ring shows the stop while walking.
//
// By keyboard the bar takes the keys while it walks (`keys`): Left, Right, Tab and Shift+Tab
// step, Up and Down turn the wheel (volume, brightness), Enter or Space clicks, the Menu key or
// Shift+F10 right-clicks (an island's menu), Esc leaves. A click leaves first, so what it
// opens gets the keyboard.
Item {
    id: walker

    // The bar's window and its screen (a ShellScreen).
    required property var window
    required property var barScreen
    property bool walking: false
    // Walking by keyboard: the bar has the keys (Bar.qml asks for them while this is true).
    property bool keys: false
    property int index: -1
    property var stops: []

    readonly property bool mine: {
        var m = Hyprland.focusedMonitor;
        return !m || !barScreen || m.name === barScreen.name;
    }

    anchors.fill: parent
    z: 1000

    // Every clickable area under `item` that is showing, in window pixels.
    function collect(item, out) {
        if (!item || item === walker || item.visible === false || item.enabled === false)
            return;
        // A MouseArea (it has both of these, and nothing else in the bar does), or an item made
        // clickable by a TapHandler.
        if (((item.acceptedButtons !== undefined && item.pressedButtons !== undefined
                && (item.acceptedButtons & Qt.LeftButton)) || W.tappable(item))
                && item.width > 0 && item.height > 0) {
            var p = item.mapToItem(null, 0, 0);
            out.push({ x: p.x, y: p.y, w: item.width, h: item.height });
        }
        var kids = item.children;
        for (var i = 0; i < kids.length; i++)
            collect(kids[i], out);
    }

    function go(i) {
        if (i < 0 || i >= stops.length)
            return;
        index = i;
        var s = stops[i];
        // The pointer goes to the stop's middle, in the monitor's own pixels.
        PadLink.send({
            cmd: "pointer",
            x: Math.round(window.margins.left + s.x + s.w / 2),
            y: Math.round(window.margins.top + s.y + s.h / 2),
            w: barScreen.width, h: barScreen.height
        });
    }

    function enter() {
        var found = [];
        collect(window.contentItem, found);
        stops = K.barStops(found);
        if (stops.length === 0) {
            PadLink.send({ cmd: "bar", active: false });
            return;
        }
        walking = true;
        go(index >= 0 && index < stops.length ? index : 0);
    }

    // The window that had the keyboard when the walk began by keyboard.
    property string opener: ""
    // `keep`: what comes next (a click's popup) takes the keyboard itself.
    function leaveKeys(keep) {
        var was = walker.keys && !keep;
        walker.keys = false;
        walker.walking = false;
        if (was)
            InputBus.giveBack(walker.opener);
    }

    // Leave the walk, give the keyboard back, then click: what the click opens (an island's
    // popup) gets the keyboard, not the bar.
    function clickAndLeave(button) {
        walker.leaveKeys(true);
        clickSoon.button = button;
        clickSoon.restart();
    }
    Timer {
        id: clickSoon
        property string button: "left"
        interval: 40
        onTriggered: PadLink.send({ cmd: "click", button: button })
    }

    Connections {
        target: InputBus
        function onBarFocus() {
            if (!walker.mine)
                return;
            if (walker.keys) {
                walker.leaveKeys();
                return;
            }
            walker.enter();
            if (walker.walking) {
                walker.opener = Hyprland.activeToplevel ? Work.normAddr(Hyprland.activeToplevel.address) : "";
                walker.keys = true;
            }
            console.log("uq-input: bar keys " + walker.keys + " (" + walker.stops.length + " stops)");
        }
    }

    // A key while walking by keyboard, from BarKeys (the bar's own surface can't take the keyboard
    // once it is mapped: Hyprland gives a layer's exclusive keyboard only when it maps).
    function key(ev) {
        if (!walker.keys)
            return;
        var k = ev.key, shift = (ev.modifiers & Qt.ShiftModifier) !== 0;
        if (k === Qt.Key_Escape)
            walker.leaveKeys();
        else if (k === Qt.Key_Left || k === Qt.Key_Backtab || (k === Qt.Key_Tab && shift))
            walker.go(K.barStep(walker.index, walker.stops.length, "left"));
        else if (k === Qt.Key_Right || k === Qt.Key_Tab)
            walker.go(K.barStep(walker.index, walker.stops.length, "right"));
        else if (k === Qt.Key_Up || k === Qt.Key_Down)
            PadLink.send({ cmd: "wheel", steps: k === Qt.Key_Up ? -1 : 1 });
        else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space)
            walker.clickAndLeave("left");
        else if (k === Qt.Key_Menu || (k === Qt.Key_F10 && shift))
            walker.clickAndLeave("right");
        else
            return;
        ev.accepted = true;
    }

    Connections {
        target: PadLink
        function onEvent(what, verb, dir) {
            if (what !== "bar")
                return;
            if (verb === "leave")
                walker.leaveKeys();
            else if (!walker.mine)
                return;
            else if (verb === "enter")
                walker.enter();
            else if (verb === "nav" && walker.walking)
                walker.go(K.barStep(walker.index, walker.stops.length, dir));
        }
        function onConnectedChanged() {
            if (!PadLink.connected)
                walker.walking = false;
        }
    }

    Rectangle {
        objectName: "barWalkRing"
        readonly property var stop: walker.walking && walker.index >= 0 ? walker.stops[walker.index] : null
        visible: stop !== null && stop !== undefined
        x: stop ? stop.x - 2 : 0
        y: stop ? stop.y - 2 : 0
        width: stop ? stop.w + 4 : 0
        height: stop ? stop.h + 4 : 0
        radius: Theme.radiusControl
        color: "transparent"
        border.color: Theme.accent
        border.width: Math.max(2, Theme.borderWidth)
    }
}
