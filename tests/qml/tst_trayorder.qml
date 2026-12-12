import QtQuick
import QtTest
import "../../shell/logic/trayorder.js" as O

// The dragged order of other apps' icons (shell.bar.options.tray.order).
TestCase {
    name: "trayorder"

    function test_keys() {
        compare(O.widgetKey("scdr"), "w:scdr");
        compare(O.trayKey({ id: "hauler" }), "t:hauler");
        compare(O.trayKey({ id: "" }), "");
        compare(O.trayKey({}), "");
        compare(O.trayKey({ id: "a\nb" }), "");
        compare(O.trayKey(null), "");
    }

    function test_sorted() {
        var items = [{ id: "a" }, { id: "b" }, { id: "c" }, { id: "" }];
        var s = O.sorted(items, O.trayKey, ["t:c", "w:x", "t:a"]);
        compare(s.map(function (i) { return i.id; }), ["c", "a", "b", ""]);
        compare(O.sorted(items, O.trayKey, []).map(function (i) { return i.id; }), ["a", "b", "c", ""]);
        compare(O.sorted(null, O.trayKey, ["t:a"]), []);
    }

    function test_steps() {
        compare(O.steps(0, 30, 1, 4), 0);
        compare(O.steps(14, 30, 1, 4), 0);
        compare(O.steps(16, 30, 1, 4), 1);
        compare(O.steps(-31, 30, 1, 4), -1);
        compare(O.steps(500, 30, 1, 4), 2, "no further than the last");
        compare(O.steps(-500, 30, 1, 4), -1, "no further than the first");
    }

    function test_moved() {
        var keys = ["t:a", "t:b", "t:c", "t:d"];
        compare(O.moved([], keys, [0, 1, 2, 3], 0, 2), ["t:b", "t:c", "t:a", "t:d"]);
        compare(O.moved([], keys, [0, 1, 2, 3], 3, -3), ["t:d", "t:a", "t:b", "t:c"]);
        compare(O.moved([], keys, [0, 1, 2, 3], 1, 0), null);
        compare(O.moved([], keys, [0, 1], 5, 1), null);
        // Hidden "t:b" keeps its place; the other group and absent apps follow.
        compare(O.moved(["w:x", "t:gone"], keys, [0, 2, 3], 0, 1),
                ["t:c", "t:b", "t:a", "t:d", "w:x", "t:gone"]);
        var many = [];
        for (var i = 0; i < 80; i++)
            many.push("t:z" + i);
        compare(O.moved(many, keys, [0, 1], 0, 1).length, O.MAX);
    }
}
