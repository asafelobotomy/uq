import QtQuick
import QtTest
import "../../shell/core"
import "../../shell/widgets"
import "../../shell/logic/widgets.js" as W

// Bar widgets fill the room they are given, widgets that hide themselves don't push the others
// under "…" (scdr's icon turned into "…" while bindleUP, GutCheck, hauler and uQbit came and
// went), and the user's dragged order is kept.
TestCase {
    id: tc
    name: "widgetfit"
    when: windowShown
    visible: true
    width: 400
    height: 400

    QtObject {
        id: fake
        property var widgets: []
        property var appActions: []
        property bool connected: false
        signal event(string name, var data)
        function call(name, args) {
            var h = Bridge.makeCall();
            Qt.callLater(function () { h._resolve(null); });
            return h;
        }
    }
    Component {
        id: hostComp
        WidgetHost {}
    }

    function entry(id, fixture, order) {
        return { id: id, name: "W " + id, slot: "bar", order: order,
                 qml_url: Qt.resolvedUrl("fixtures/widgets/" + fixture + "/Widget.qml").toString(),
                 visible: true };
    }
    function ids(list) {
        return list.map(function (w) { return w.id; });
    }

    function init() {
        fake.widgets = [];
        Widgets.revs = ({});
        Widgets.shownCount = ({});
        Widgets.reported = ({});
        Widgets.bridge = fake;
        Widgets.failures = W.failures();
        Widgets.log = [];
    }
    function cleanup() {
        Widgets.bridge = Bridge;
    }

    function test_bar_cap() {
        compare(W.barCap(3, 4, -1), 3);
        compare(W.barCap(6, 4, -1), 4, "at most max, … beside");
        compare(W.barCap(5, 4, 6), 5, "room for all: no …");
        compare(W.barCap(6, 4, 6), 6);
        compare(W.barCap(7, 4, 6), 5, "one cell kept for …");
        compare(W.barCap(2, 4, 0), 0);
    }

    // The owner's bar: four widgets before scdr, one of them hidden (uQbit not running).
    function test_hidden_widgets_dont_push_others_under_more() {
        fake.widgets = [entry("bindleup", "good", 20), entry("gutcheck", "good", 25),
                        entry("hauler", "good", 50), entry("uqbit", "hider", 55), entry("scdr", "good", 60)];
        var h = createTemporaryObject(hostComp, tc, { kind: "bar", bridge: fake });
        tryCompare(h, "loadedCount", 4);
        compare(h.overflow, []);
        verify(!h.moreShown);
        var scdr = h.slotAt(4);
        verify(scdr.visible, "scdr stays on the bar");
        // uQbit starts: five on show, the fifth goes under "…" at the old limit of four...
        h.slotAt(3).item.hidden = false;
        tryCompare(h, "loadedCount", 4);
        compare(ids(h.overflow), ["scdr"]);
        verify(!scdr.visible && scdr.parked);
        verify(!scdr.item.ctx.view.shown, "parked: its view counts as hidden");
        // ...but with room for six (the Status island's), all five show.
        h.fitCells = 6;
        tryCompare(h, "loadedCount", 5);
        compare(h.overflow, []);
        verify(scdr.visible);
    }

    function test_user_order_and_drag() {
        fake.widgets = [entry("a", "good", 10), entry("b", "good", 20), entry("c", "good", 30)];
        var h = createTemporaryObject(hostComp, tc, { kind: "bar", bridge: fake, order: ["w:c"] });
        tryCompare(h, "loadedCount", 3);
        compare(ids(h.widgets), ["c", "a", "b"]);
        var got = null;
        h.reordered.connect(function (o) { got = o; });
        // "c" dragged two cells to the right.
        h.reorder(0, 2 * (h.cell + h.spacing) + 3);
        compare(got, ["w:a", "w:b", "w:c"]);
        h.order = got;
        compare(ids(h.widgets), ["a", "b", "c"]);
        // A tiny drag moves nothing.
        got = null;
        h.reorder(0, 4);
        compare(got, null);
    }
}
