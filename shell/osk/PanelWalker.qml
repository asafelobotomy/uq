import QtQuick
import "../core"
import "../logic/padwalk.js" as W

// The controller's walk over one open panel: while the panel shows, the d-pad steps from one
// clickable thing in it to the next (uqpad moves the real pointer there, so it lights up as
// under a mouse, and A is a real click). A ring shows where it is. Put one in a panel's window:
//
//     PanelWalker { window: root; active: root.visible }
//
// The pointer is first sent to where the panel should be on its screen; the panel then sees
// where it really landed (a HoverHandler) and the difference is kept, so it is right however
// the window is anchored.
Item {
    id: walker

    // The panel's window (a PanelWindow) and whether it is showing.
    required property var window
    property bool active: false
    // The item searched for stops; the whole window when not set.
    property Item scope: null
    property bool walking: false
    property var stop: null
    // The last place asked for, in window pixels, and how far off the pointer landed.
    property point target: Qt.point(-1, -1)
    property point offset: Qt.point(0, 0)
    property bool settled: false
    // Where the pointer is, and the places it has left or was sent to on the way to `target`: one
    // more word from there (Qt repeats itself as the panel changes, and a quick next step
    // overtakes the last) says nothing about where this step landed.
    property point seen: Qt.point(-1, -1)
    property var passed: []
    // The pointer is on the stop the ring shows (for the live check).
    property bool aimed: false

    anchors.fill: parent
    z: 1000

    function kind(item) {
        // A MouseArea, a button or switch (QtQuick.Controls), a slider, a text field.
        if (item.acceptedButtons !== undefined && item.pressedButtons !== undefined)
            return (item.acceptedButtons & Qt.LeftButton) ? "area" : "";
        // A plain item made clickable by a TapHandler (it sits in the item's resources).
        if (W.tappable(item))
            return "area";
        if (item.checkable !== undefined && item.down !== undefined)
            return "button";
        if (item.visualPosition !== undefined && item.stepSize !== undefined)
            return "slider";
        if (item.cursorPosition !== undefined && item.readOnly === false)
            return "field";
        return "";
    }

    function collect(item, out) {
        if (!item || item === walker || item.visible === false || item.enabled === false)
            return;
        var k = kind(item);
        if (k !== "" && item.width > 0 && item.height > 0) {
            var p = item.mapToItem(null, 0, 0);
            var a = { x: p.x, y: p.y, w: item.width, h: item.height };
            // A slider: one of ours says so with `padAim`, where its handle is (0..1).
            if (item.padAim !== undefined)
                a.at = Math.max(0.03, Math.min(0.97, item.padAim));
            else if (k === "slider" && item.horizontal !== false)
                a.at = Math.max(0.03, Math.min(0.97, item.visualPosition));
            out.push(a);
            // What is inside a control is the control's own business.
            if (k !== "area")
                return;
        }
        var kids = item.children;
        for (var i = 0; i < kids.length; i++)
            collect(kids[i], out);
    }

    function found() {
        var out = [];
        collect(scope ? scope : window.contentItem, out);
        return W.stops(out, window.width, window.height);
    }

    // Where the window's top left should be on its screen, from its anchors and margins.
    function origin() {
        var s = window.screen, a = window.anchors, m = window.margins;
        var sw = s ? s.width : 0, sh = s ? s.height : 0;
        var x = a.left ? m.left : a.right ? sw - m.right - window.width : (sw - window.width) / 2;
        var y = a.top ? m.top : a.bottom ? sh - m.bottom - window.height : (sh - window.height) / 2;
        return Qt.point(x, y);
    }

    function aimAt(x, y) {
        var s = window.screen;
        if (!s)
            return;
        var o = origin();
        PadLink.send({
            cmd: "pointer",
            x: Math.max(0, Math.round(o.x + offset.x + x)),
            y: Math.max(0, Math.round(o.y + offset.y + y)),
            w: s.width, h: s.height
        });
    }

    function nav(dir) {
        var list = found();
        if (list.length === 0) {
            walking = false;
            return;
        }
        // The panel may have changed under the ring (a row went, a page turned): carry on from
        // whatever is now nearest to where it was.
        var from = walking && stop ? W.nearest(list, target.x, target.y) : -1;
        // On a slider, left and right turn the wheel over it: the slider steps, the ring stays.
        if (from >= 0 && list[from].at !== undefined && (dir === "left" || dir === "right")) {
            PadLink.send({ cmd: "wheel", steps: dir === "right" ? -1 : 1 });
            stop = list[from];
            return;
        }
        var i = W.step(list, from, dir);
        stop = list[i];
        var c = W.aim(stop);
        // Copies: a point put in a list as it is would follow the property.
        var left = { x: seen.x, y: seen.y }, meant = { x: target.x, y: target.y };
        passed = settled ? [left] : passed.concat([left, meant]);
        target = Qt.point(c.x, c.y);
        settled = false;
        // It may be there already: then it doesn't move, and nothing is heard of it.
        aimed = W.near(seen, target);
        walking = true;
        aimAt(c.x, c.y);
    }

    // The pointer is at (x, y) of the window. Once per step: it landed somewhere else than asked, so
    // the window isn't where the anchors said. Keep the difference and go again.
    function landed(x, y) {
        var at = Qt.point(x, y);
        seen = at;
        if (!walking)
            return;
        aimed = W.near(at, target);
        if (settled || (!aimed && passed.some(function (p) { return W.near(at, p); })))
            return;
        settled = true;
        if (!aimed) {
            offset = Qt.point(offset.x + target.x - x, offset.y + target.y - y);
            aimAt(target.x, target.y);
        }
    }

    onActiveChanged: {
        if (active) {
            PadLink.openPanel(walker);
        } else {
            PadLink.closePanel(walker);
            walking = false;
            stop = null;
        }
    }
    Component.onCompleted: if (active) PadLink.openPanel(walker)
    Component.onDestruction: PadLink.closePanel(walker)

    // On the item the walker sits in, not on the walker: a HoverHandler on this full-window
    // cover, drawn above everything, takes the hover from every row and tab under it (Qt 6.12),
    // so nothing in the panel lit up under the mouse. On a parent it is hovered alongside them.
    HoverHandler {
        id: hover
        parent: walker.parent
        onPointChanged: if (hovered) walker.landed(point.scenePosition.x, point.scenePosition.y)
        onHoveredChanged: if (!hovered) walker.seen = Qt.point(-1, -1)
    }

    Rectangle {
        objectName: "panelWalkRing"
        visible: walker.walking && walker.stop !== null
        x: walker.stop ? walker.stop.x - 2 : 0
        y: walker.stop ? walker.stop.y - 2 : 0
        width: walker.stop ? walker.stop.w + 4 : 0
        height: walker.stop ? walker.stop.h + 4 : 0
        radius: Theme.radiusControl
        color: "transparent"
        border.color: Theme.accent
        border.width: Math.max(2, Theme.borderWidth)
    }
}
