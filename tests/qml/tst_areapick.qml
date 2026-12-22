import QtQuick
import QtTest
import "../../shell/logic/areapick.js" as A

TestCase {
    name: "areapick"

    readonly property var monitors: [
        { name: "eDP-1", activeWorkspace: { id: 1 }, specialWorkspace: { id: 0 } },
        { name: "HDMI-A-1", activeWorkspace: { id: 2 }, specialWorkspace: { id: -98 } }
    ]
    function client(ws, x, y, w, h, extra) {
        var c = { workspace: { id: ws }, at: [x, y], size: [w, h], mapped: true, hidden: false,
                  floating: false, fullscreen: 0, focusHistoryID: 5, title: "t" };
        for (var k in extra)
            c[k] = extra[k];
        return c;
    }

    function test_visible_windows_and_order() {
        var cs = [
            client(1, 0, 0, 100, 100, { title: "tiled", focusHistoryID: 1 }),
            client(1, 10, 10, 50, 50, { title: "floating", floating: true, focusHistoryID: 3 }),
            client(3, 0, 0, 100, 100, { title: "other workspace" }),
            client(1, 0, 0, 100, 100, { title: "hidden", hidden: true }),
            client(1, 0, 0, 100, 100, { title: "unmapped", mapped: false }),
            client(-98, 2000, 0, 300, 300, { title: "scratchpad", focusHistoryID: 9 }),
            client(2, 2000, 0, 800, 600, { title: "tiled 2", focusHistoryID: 0 }),
            client(1, 0, 0, 0, 100, { title: "empty" }),
            { workspace: { id: 1 }, title: "no geometry" }
        ];
        var v = A.visibleWindows(cs, monitors);
        compare(v.map(function (w) { return w.title; }), ["scratchpad", "floating", "tiled 2", "tiled"]);
        compare(v[1], { x: 10, y: 10, w: 50, h: 50, title: "floating" });
        compare(A.visibleWindows(null, null), []);
        compare(A.visibleWindows([client(1, 0, 0, 5, 5, {})], "junk"), []);
    }

    function test_window_at() {
        var v = [{ x: 10, y: 10, w: 50, h: 50 }, { x: 0, y: 0, w: 100, h: 100 }];
        compare(A.windowAt(v, 20, 20), v[0]);
        compare(A.windowAt(v, 5, 5), v[1]);
        compare(A.windowAt(v, 60, 60), v[1]);
        compare(A.windowAt(v, 100, 5), null);
    }

    function test_rects() {
        compare(A.rectFrom(50, 40, 10, 100), { x: 10, y: 40, w: 40, h: 60 });
        verify(A.isDrag({ x: 0, y: 0, w: 4, h: 4 }));
        verify(!A.isDrag({ x: 0, y: 0, w: 3, h: 40 }));
        verify(!A.isDrag(null));
        var screen = { x: 1920, y: 0, w: 1280, h: 720 };
        compare(A.clip({ x: 1800, y: -10, w: 300, h: 100.4 }, screen), { x: 1920, y: 0, w: 180, h: 90 });
        compare(A.clip({ x: 0, y: 0, w: 100, h: 100 }, screen), null);
        compare(A.geometry({ x: -5, y: 7.4, w: 100.6, h: 20 }), "-5,7 101x20");
        compare(A.sizeLabel({ w: 640, h: 480 }), "640 × 480");
        compare(A.sizeLabel(null), "");
    }

    function test_commands() {
        var r = { x: 10, y: 20, w: 30, h: 40 };
        compare(A.command("shot", { kind: "area", rect: r }, true), ["uq-screenshot", "area", "10,20 30x40"]);
        compare(A.command("shot", { kind: "window", rect: r }, false), ["uq-screenshot", "area", "10,20 30x40"]);
        compare(A.command("shot", { kind: "screen", output: "DP-1" }, false), ["uq-screenshot", "screen", "DP-1"]);
        compare(A.command("record", { kind: "area", rect: r }, false), ["uq-record", "start", "area", "10,20 30x40"]);
        compare(A.command("record", { kind: "window", rect: r }, true), ["uq-record", "start", "--audio", "area", "10,20 30x40"]);
        compare(A.command("record", { kind: "screen", output: "HDMI-A-1" }, true), ["uq-record", "start", "--audio", "screen", "HDMI-A-1"]);
        compare(A.command("record", { kind: "screen", output: "a b" }, false), null);
        compare(A.command("record", { kind: "screen", output: "--x;y" }, false), null);
        compare(A.command("record", { kind: "area", rect: { x: 0, y: 0, w: 0, h: 5 } }, false), null);
        compare(A.command("record", { kind: "area", rect: null }, false), null);
        compare(A.command("record", { kind: "nope", rect: r }, false), null);
        compare(A.command("other", { kind: "area", rect: r }, false), null);
        compare(A.command("shot", null, false), null);
        compare(A.command("read", { kind: "window", rect: r }, true), ["uqctl", "read", "area", "10,20 30x40"]);
        compare(A.command("read", { kind: "screen", output: "DP-1" }, true), ["uqctl", "read", "screen", "DP-1"]);
        verify(A.validPurpose("shot") && A.validPurpose("record") && !A.validPurpose("x"));
        verify(A.hint("record").indexOf("record it") > 0);
        verify(A.hint("shot").indexOf("capture it") > 0);
    }
}
