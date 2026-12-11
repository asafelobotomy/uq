pragma ComponentBehavior: Bound
// A window moved with the pointer: while it is held, the screen shows where it would go if let go here (the frame a dragged tab shows); when it is let go, it is placed there.
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import "../../core"
import "../../services"
import "../../wallpaper"
import "../../logic/edges.js" as Edges
import "../../logic/mousehold.js" as Hold
import "../../logic/pages.js" as Pages
import "../../logic/work.js" as Work

Connections {
    // Passed in from ScreenPages.qml.
    property var root

    target: WindowDrag
    function onCursorChanged() {
        var c = WindowDrag.cursor, lifted = Hold.address(WindowDrag.seen.lifted);
        var at = c === null || lifted === "" ? null : Hold.place(root.monitors, c.x, c.y);
        PageActions.dropHint = at === null ? null : {
            screen: at.screen, address: lifted, x: at.x, y: at.y, drop: true,
            holdX: 0, holdY: 0, width: 0, height: 0, title: "", icon: "", ghost: false
        };
    }
    function onActiveChanged() {
        if (WindowDrag.active) {
            root.preDrag = root.tiled;
            root.preStarts = root.starts;
            root.preRight = root.right;
        }
    }
    function onEnded() {
        PageActions.dropHint = null;
        root.pendingDrop = WindowDrag.drop;
        dropNow();
    }

    // Let go of: placed by the drop rule at once, from the windows as they were when the move
    // began, without waiting for fresh lists (Hyprland showed it stacked in the column under the
    // pointer meanwhile). The move goes by the window's place as Hyprland has it then, and nothing
    // is done if it went to another workspace. What this can't place waits for the look after
    // the drop (root.applyPendingDrop).
    function dropNow() {
        var d = root.pendingDrop;
        if (d === null || d.address === "" || d.x === null || !root.enabled)
            return;
        var pre = root.listHolding(root.preDrag, d.address), at = Hold.place(root.monitors, d.x, d.y);
        if (pre === null || at === null)
            return;
        // The pages as the preview showed them (see root.applyPendingDrop).
        root.starts = root.preStarts;
        root.right = root.preRight;
        var ws = typeof pre[0].ws === "number" ? pre[0].ws : undefined;
        if (root.dropPlanFor(at.screen, d.address, at.x, pre) !== null) {
            if (root.dropTab(at.screen, d.address, at.x, pre, true, ws))
                root.pendingDrop = null;
            return;
        }
        // Let go of over its own place, where the rule changes nothing: back there, as it was.
        // Hyprland, having closed the columns up behind it, stacked it into the window that slid
        // into its place.
        var own = pre.filter(function (w) { return w.address === d.address; })[0];
        if (own && d.x >= own.x && d.x < own.x + own.w) {
            root.putBack(d.address, pre, d.full, true, ws);
            root.pendingDrop = null;
        }
    }
}
