import QtQuick
import "../core"
import "../logic/widgets.js" as W
import "../logic/trayorder.js" as Order

// The slots of one kind (Phase 4 spec §2.2). "bar": one-cell icons in a row, as many as `fitCells`
// (or at most `max`), the rest listed under a "…" button (overflowClicked; the bar shows them in a
// popup); a widget that hides itself takes no place and doesn't count. With `reorderable` an icon
// can be dragged sideways (`reordered` hands the new `order`, logic/trayorder.js). "quick": one row
// per tile, full width, for the Apps group of quick settings. Delegates are kept across list
// updates, so a widget isn't reloaded when another one comes or goes.
Item {
    id: host

    property string kind: "bar"
    property var registry: Widgets
    property var bridge: Bridge
    property int max: W.BAR_MAX
    property int cell: 26
    property int spacing: Theme.gapIn
    // False while the bar or panel holding these slots isn't showing.
    property bool onScreen: true
    // The cells the bar has room for; -1: at most `max`.
    property int fitCells: -1
    // The user's order (logic/trayorder.js keys); widgets not in it keep their own order.
    property var order: []
    property bool reorderable: false
    signal reordered(var order)
    property var widgets: kind === "bar"
        ? Order.sorted(W.inSlot(registry.list, "bar"), function (w) { return Order.widgetKey(w.id); }, order)
        : W.inSlot(registry.list, "quick")
    // Indices of the slots that are loaded and not hidden by their widget, left to right.
    property var shownSlots: []
    readonly property int cap: kind === "bar" ? W.barCap(shownSlots.length, max, fitCells) : shownSlots.length
    // Bar: the widgets listed under "…" (loaded here too, but parked).
    readonly property var overflow: kind === "bar"
        ? shownSlots.slice(cap).map(function (i) { return host.widgets[i]; }).filter(function (w) { return !!w; })
        : []
    // Slots on show.
    readonly property int loadedCount: cap
    property bool showMore: kind === "bar"
    readonly property bool moreShown: showMore && overflow.length > 0

    signal overflowClicked(Item anchor)
    // A slot asked to open or close its widget's popup (or detail view).
    signal popupRequested(Item slot, bool open)

    implicitWidth: kind === "bar" ? grid.implicitWidth : 200
    implicitHeight: grid.implicitHeight

    // The slot at index i (tests, popups), or null.
    function slotAt(i) {
        return rep.itemAt(i);
    }

    function recount() {
        var on = [];
        for (var i = 0; i < rep.count; i++) {
            var it = rep.itemAt(i);
            if (it && it.shown)
                on.push(i);
        }
        if (JSON.stringify(on) !== JSON.stringify(shownSlots))
            shownSlots = on;
    }

    // The icon in slot `at` was dragged `dx` pixels.
    function reorder(at, dx) {
        var from = shownSlots.indexOf(at), n = Math.min(cap, shownSlots.length);
        var next = Order.moved(order, widgets.map(function (w) { return Order.widgetKey(w.id); }),
                               shownSlots.slice(0, n), from, Order.steps(dx, cell + spacing, from, n));
        if (next !== null)
            reordered(next);
    }

    // Bring `entries` in with as few model changes as possible.
    function sync(list) {
        var want = list || [];
        var ids = want.map(function (w) { return w.id; });
        for (var r = entries.count - 1; r >= 0; r--)
            if (ids.indexOf(entries.get(r).wid) < 0)
                entries.remove(r);
        for (var i = 0; i < want.length; i++) {
            var w = want[i];
            var at = -1;
            for (var j = i; j < entries.count; j++)
                if (entries.get(j).wid === w.id) {
                    at = j;
                    break;
                }
            if (at < 0) {
                entries.insert(i, { wid: w.id, name: w.name, qmlUrl: w.qmlUrl });
                continue;
            }
            if (at !== i)
                entries.move(at, i, 1);
            if (entries.get(i).name !== w.name)
                entries.setProperty(i, "name", w.name);
            if (entries.get(i).qmlUrl !== w.qmlUrl)
                entries.setProperty(i, "qmlUrl", w.qmlUrl);
        }
        Qt.callLater(recount);
    }

    onWidgetsChanged: sync(widgets)
    Component.onCompleted: sync(widgets)

    ListModel {
        id: entries
    }

    Grid {
        id: grid
        width: host.kind === "bar" ? implicitWidth : host.width
        rows: host.kind === "bar" ? 1 : 0
        columns: host.kind === "bar" ? 0 : 1
        spacing: host.spacing
        verticalItemAlignment: Grid.AlignVCenter

        Repeater {
            id: rep
            model: entries
            delegate: Slot {
                id: s
                required property string wid
                required property string name
                required property string qmlUrl
                kind: host.kind
                cell: host.cell
                registry: host.registry
                bridge: host.bridge
                onScreen: host.onScreen
                width: host.kind === "bar" ? host.cell : grid.width
                widget: ({ id: wid, name: name, qmlUrl: qmlUrl })
                parked: host.kind === "bar" && host.shownSlots.indexOf(index) >= host.cap
                z: grip.dragging ? 10 : 0
                transform: Translate { x: grip.shift }
                onShownChanged: host.recount()
                onPopupRequested: function (open) { host.popupRequested(s, open); }
                required property int index
                ReorderGrip {
                    id: grip
                    allowed: host.reorderable && host.kind === "bar" && s.visible
                    onDropped: function (dx) { host.reorder(s.index, dx); }
                }
            }
            onItemAdded: host.recount()
            onItemRemoved: Qt.callLater(host.recount)
        }

        // "…": the widgets that don't fit.
        UqPick {
            id: more
            objectName: "more"
            visible: host.moreShown
            width: host.cell
            height: host.cell
            hovered: moreMouse.containsMouse
            Accessible.role: Accessible.Button
            Accessible.name: "More widgets"
            Accessible.onPressAction: host.overflowClicked(more)
            UqText {
                anchors.centerIn: parent
                text: "…"
                color: Theme.textMuted
            }
            MouseArea {
                id: moreMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: host.overflowClicked(more)
            }
        }
    }
}
