import QtQuick
import Quickshell.Hyprland
import "../core"
import "../logic/osk.js" as K

// The controller's walk along one bar: a tap of Select puts the pointer on the first thing on
// the bar, left and right step to the next (uqpad moves the real pointer there, so the item
// lights up as under a mouse and a click is a real click). One per bar; only the bar on the
// focused monitor answers. A ring shows the stop while walking.
Item {
    id: walker

    // The bar's window and its screen (a ShellScreen).
    required property var window
    required property var barScreen
    property bool walking: false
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
        // A MouseArea: it has both of these, and nothing else in the bar does.
        if (item.acceptedButtons !== undefined && item.pressedButtons !== undefined
                && (item.acceptedButtons & Qt.LeftButton) && item.width > 0 && item.height > 0) {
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

    Connections {
        target: PadLink
        function onEvent(what, verb, dir) {
            if (what !== "bar")
                return;
            if (verb === "leave")
                walker.walking = false;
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
