import QtQuick
import QtTest
import "../../shell/logic/overview.js" as O

TestCase {
    name: "overview"

    function win(addr, ws, extra) {
        var w = { address: addr, title: addr, cls: "app", ws: ws, wsName: String(ws), x: 0, y: 0, w: 1600, h: 1000, minimised: false };
        for (var k in (extra || {}))
            w[k] = extra[k];
        return w;
    }
    function addrs(list) { return list.map(function (w) { return w.address; }); }
    function keys(list) { return list.map(function (c) { return c.key; }); }

    function test_a_card_for_each_workspace_in_use_the_focused_one_and_a_new_one() {
        var got = O.cards([win("b", 4, { x: 900 }), win("a", 4), win("c", 1),
                           win("m", -98, { minimised: true, wsName: "special:minimized" }),
                           win("s", -99, { wsName: "special:magic" })],
                          [{ id: 4, monitor: "DP-1" }], 2);
        compare(keys(got), ["ws1", "ws2", "ws4", "minimised", "new"]);
        compare(addrs(got[2].wins), ["a", "b"], "left to right");
        compare(got[2].monitor, "DP-1");
        verify(got[1].focused);
        compare(got[1].wins.length, 0);
        compare(got[4].id, 3, "the lowest workspace not in use");
    }

    function test_no_windows_still_has_somewhere_to_go() {
        compare(keys(O.cards([], [], 1)), ["ws1", "new"]);
        compare(keys(O.cards(null, null, -1)), ["new"]);
    }

    function test_the_search_keeps_matching_windows_and_drops_empty_cards() {
        var all = O.cards([win("a", 1, { title: "Inbox", cls: "thunderbird" }), win("b", 1, { title: "Notes" }),
                           win("c", 2, { title: "Other" })], [], 1);
        var got = O.filter(all, " BIRD in ");
        compare(keys(got), ["ws1"]);
        compare(addrs(got[0].wins), ["a"]);
        compare(all[0].wins.length, 2, "the full list is untouched");
        compare(O.filter(all, "  "), all);
        compare(O.filter(all, "zzz").length, 0);
    }

    function test_cards_fill_the_board_and_stay_inside_it() {
        for (var n = 1; n <= 12; n++) {
            var g = O.grid(n, 1800, 900, 20, 16 / 9, 30), rows = Math.ceil(n / g.cols);
            verify(g.cardW > 0);
            verify(g.cols * g.cardW + (g.cols - 1) * 20 <= 1800, n + " across");
            verify(rows * g.cardH + (rows - 1) * 20 <= 900, n + " down");
        }
        compare(O.grid(2, 1800, 900, 20, 16 / 9, 30).cols, 2);
    }

    function test_pictures_keep_their_shape_and_never_overlap() {
        var wins = [win("a", 1), win("b", 1, { w: 400, h: 1000 }), win("c", 1, { w: 3000, h: 500 }), win("d", 1), win("e", 1)];
        var rects = O.fit(wins, 600, 340, 8);
        compare(rects.length, 5);
        rects.forEach(function (r, i) {
            verify(r.x >= 0 && r.y >= 0 && r.x + r.w <= 600 && r.y + r.h <= 340, "inside " + i);
            verify(Math.abs(r.w / r.h - O.aspectOf(wins[i])) < 0.05, "shape " + i);
            for (var j = 0; j < i; j++) {
                var q = rects[j];
                verify(r.x >= q.x + q.w || q.x >= r.x + r.w || r.y >= q.y + q.h || q.y >= r.y + r.h, i + " over " + j);
            }
        });
        compare(O.fit([], 600, 340, 8), []);
        verify(O.fit([win("a", 1, { w: 0, h: 0 })], 600, 340, 8)[0].w > 0, "a window of unknown size");
    }

    function board(wins, focused) {
        var c = O.cards(wins, [], focused), g = O.grid(c.length, 1800, 900, 20, 16 / 9, 30);
        return O.items(c, g, 20, 10, 30);
    }

    function test_it_starts_on_the_window_used_before() {
        var it = board([win("a", 1), win("b", 2), win("c", 3)], 1);
        compare(it[O.start(it, ["a", "c", "b"])].win.address, "c");
        compare(O.start(it, ["a"]), 0);
        compare(O.start([], []), -1);
    }

    function test_the_arrows_go_to_the_nearest_window_and_reach_an_empty_card() {
        // Workspaces 1 and 2 over 3 and the new one.
        var it = board([win("a", 1), win("b", 1, { x: 2000 }), win("c", 2), win("d", 3)], 1);
        var at = function (addr) { return it.findIndex(function (i) { return i.win && i.win.address === addr; }); };
        compare(O.step(it, at("a"), "right"), at("b"));
        compare(O.step(it, at("b"), "right"), at("c"));
        compare(O.step(it, at("c"), "right"), at("c"), "nothing further");
        compare(O.step(it, at("a"), "down"), at("d"));
        compare(it[O.step(it, at("d"), "right")].kind, "space");
        compare(O.step(it, 0, "prev"), it.length - 1);
        compare(O.step(it, it.length - 1, "next"), 0);
        // Every item can be reached from the first with the arrows.
        var seen = {}, todo = [0];
        while (todo.length > 0) {
            var i = todo.pop();
            if (seen[i])
                continue;
            seen[i] = true;
            ["left", "right", "up", "down"].forEach(function (h) { todo.push(O.step(it, i, h)); });
        }
        compare(Object.keys(seen).length, it.length);
    }

    function test_a_drop_moves_restores_or_minimises() {
        var c = O.cards([win("a", 1), win("m", -98, { minimised: true })], [], 1);
        compare(O.moveCall(win("a", 1), c[0]), null, "where it is");
        compare(O.moveCall(win("a", 1), c[2]), ["move", { address: "a", workspace: 2 }]);
        compare(O.moveCall(win("a", 1), c[1]), ["minimise", { address: "a", from_ws: 1 }]);
        compare(O.moveCall(c[1].wins[0], c[0]), ["restore", { address: "m", to_ws: 1 }]);
        compare(O.moveCall(c[1].wins[0], c[1]), null);
        compare(O.moveCall(null, c[0]), null);
    }

    function test_the_card_under_a_point() {
        var g = { cols: 2, cardW: 100, cardH: 50 };
        compare(O.cardAt(3, g, 10, 5, 5), 0);
        compare(O.cardAt(3, g, 10, 105, 5), -1, "between two");
        compare(O.cardAt(3, g, 10, 115, 5), 1);
        compare(O.cardAt(3, g, 10, 5, 65), 2);
        compare(O.cardAt(3, g, 10, 115, 65), -1, "no fourth card");
    }
}
