import QtQuick
import QtTest
import "../../shell/core"
import "../../shell/bar/islands"
import "../../shell/logic/barlayout.js" as L
import "../../shell/logic/barparts.js" as Parts

// Editing the bar: an island sent to another zone, the parts an island shows, undo, and the
// lists that scroll (the Bar editor and an island's settings use them). The forms themselves
// need Quickshell: scripts/baredit-live.sh clicks through them on a real session.
Item {
    id: root
    width: 400
    height: 300

    // --- a list that scrolls ---
    FollowFlick {
        id: flick
        width: 200
        height: 100
        contentHeight: rows.height
        Column {
            id: rows
            width: 190
            Repeater {
                model: 10
                Rectangle {
                    required property int index
                    objectName: "row" + index
                    width: 190
                    height: 30
                    activeFocusOnTab: true
                }
            }
        }
    }

    TestCase {
        id: tc
        name: "baredit"
        when: windowShown

        property var sent: []

        function ids(list) {
            return list.map(function (i) { return i.id; });
        }
        function bar() {
            return { start: [{ id: "system" }, { id: "work" }], center: [],
                     end: [{ id: "clock" }, { id: "notif" }, { id: "status" }], options: {} };
        }
        // What the bar last asked uqd to save, taken as saved: the settings come back changed.
        function echo() {
            var req = JSON.parse(sent[sent.length - 1]);
            compare(req.call, "SetBarLayout");
            BarLayout.values = { shell: { bar: req.args[0] } };
            return req.args[0];
        }

        function init() {
            sent = [];
            Bridge.reset();
            Bridge.writer = function (s) { tc.sent.push(s); };
            Bridge.processStarted();
            BarLayout.values = { shell: { bar: bar() } };
            BarLayout.undoStack = [];
            BarLayout.selected = "";
            BarLayout.editing = false;
        }

        function test_an_island_goes_to_a_zones_inner_end() {
            var b = L.layout({ shell: { bar: bar() } });
            var c = L.moveZone(b, "end", 0, "center");
            compare(ids(c.center), ["clock"]);
            compare(ids(c.end), ["notif", "status"]);
            // Left grows to the right, Right grows to the left: the island lands beside the middle.
            compare(ids(L.moveZone(b, "end", 2, "start").start), ["system", "work", "status"]);
            compare(ids(L.moveZone(b, "start", 0, "end").end), ["system", "clock", "notif", "status"]);
            compare(L.moveZone(b, "end", 0, "end"), null, "already there");
            compare(L.moveZone(b, "end", 0, "middle"), null);
            compare(L.moveZone(b, "end", 9, "start"), null);
        }

        function test_parts_are_on_unless_turned_off() {
            compare(Parts.partsOf("system").map(function (p) { return p.id; }), ["workspaces", "dock"]);
            compare(Parts.partsOf("status").length, 6);
            compare(Parts.partsOf("sysmon").length, 4);
            compare(Parts.partsOf("clock"), []);
            verify(Parts.on(undefined, "dock") && Parts.on({}, "dock") && Parts.on({ dock: true }, "dock"));
            verify(!Parts.on({ dock: false }, "dock"));
            // Every switch is written out, so uqd gets a whole, valid object.
            compare(Parts.withPart("system", {}, "dock", false), { workspaces: true, dock: false });
            compare(Parts.withPart("system", { workspaces: false }, "dock", false), { workspaces: false, dock: false });
            compare(Parts.withPart("sysmon", { gpu: false }, "gpu", true), { cpu: true, mem: true, gpu: true, temp: true });
            compare(Parts.withPart("system", {}, "fans", true), null);
            compare(Parts.withPart("clock", {}, "dock", true), null);
        }

        function test_undo_stack_keeps_distinct_layouts_up_to_a_limit() {
            var s = Parts.pushUndo([], { start: [] }, 3, "end:0");
            compare(s.length, 1);
            compare(Parts.pushUndo(s, { start: [] }, 3, "").length, 1, "the same layout isn't kept twice");
            for (var i = 0; i < 5; i++)
                s = Parts.pushUndo(s, { start: [{ id: "n" + i }] }, 3, "");
            compare(s.length, 3);
            compare(Parts.lastUndo(s).layout.start[0].id, "n4");
            compare(Parts.lastUndo([]), null);
        }

        function test_undo_puts_back_a_removed_island_and_the_choice() {
            verify(!BarLayout.canUndo);
            verify(!BarLayout.undo());
            BarLayout.editing = true;
            BarLayout.selected = "end:1";
            verify(BarLayout.remove("end", 1));
            compare(BarLayout.selected, "");
            compare(ids(echo().end), ["clock", "status"]);
            verify(BarLayout.canUndo);
            verify(BarLayout.undo());
            compare(ids(echo().end), ["clock", "notif", "status"]);
            compare(BarLayout.selected, "end:1", "the island that was chosen is chosen again");
            verify(!BarLayout.canUndo);
        }

        function test_undo_walks_back_through_moves_options_and_reset() {
            BarLayout.editing = true;
            BarLayout.selected = "end:0";
            verify(BarLayout.moveZone("end", 0, "center"));
            compare(BarLayout.selected, "center:0");
            echo();
            verify(BarLayout.setOptions("system", { workspaces: false, dock: true }));
            compare(echo().options.system.workspaces, false);
            verify(BarLayout.reset());
            var r = echo();
            compare(ids(r.end), ["clock", "notif", "security", "tray", "status"]);
            compare(r.options.system.workspaces, false, "a reset keeps the islands' options");
            compare(BarLayout.undoStack.length, 3);
            BarLayout.undo();
            compare(ids(echo().center), ["clock"], "the reset is undone");
            BarLayout.undo();
            compare((echo().options || {}).system, undefined);
            BarLayout.undo();
            var back = echo();
            compare(ids(back.center), []);
            compare(ids(back.end), ["clock", "notif", "status"]);
            compare(BarLayout.selected, "end:0");
        }

        function test_a_change_that_changes_nothing_isnt_an_undo_step() {
            verify(BarLayout.setOptions("clock", {}));
            echo();
            var n = BarLayout.undoStack.length;
            BarLayout.setOptions("clock", {});
            compare(BarLayout.undoStack.length, n);
        }

        function find(item, name) {
            if (item.objectName === name)
                return item;
            for (var i = 0; i < item.children.length; i++) {
                var f = find(item.children[i], name);
                if (f)
                    return f;
            }
            return null;
        }

        function test_scrolling_list_follows_the_keyboard_and_marks_its_place() {
            verify(flick.scrolls);
            var mark = find(flick, "scrollMark");
            verify(mark !== null && mark.visible);
            compare(flick.contentY, 0);
            flick.reveal(find(flick, "row9"));
            compare(flick.contentY, 200, "the last row is in view");
            verify(mark.y > 0);
            flick.reveal(find(flick, "row0"));
            compare(flick.contentY, 0);
            flick.reveal(find(flick, "row2"));
            compare(flick.contentY, 0, "a row in view moves nothing");
            flick.reveal(root);
            compare(flick.contentY, 0, "an item outside is ignored");
        }
    }
}
