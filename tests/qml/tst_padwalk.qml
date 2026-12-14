import QtQuick
import QtTest
import "../../shell/logic/padwalk.js" as W
import "../../shell/osk"

TestCase {
    name: "padwalk"

    // Two rows of three buttons and a wide slider under them, in a 300 x 200 window.
    function grid() {
        var a = [{ x: 0, y: 0, w: 300, h: 200 }];   // the click-away backdrop
        for (var r = 0; r < 2; r++)
            for (var c = 0; c < 3; c++)
                a.push({ x: 10 + c * 100, y: 10 + r * 50, w: 80, h: 30 });
        a.push({ x: 10, y: 120, w: 280, h: 20, at: 0.25 });
        return a;
    }

    function test_stops_drop_the_backdrop_and_read_like_text() {
        var s = W.stops(grid(), 300, 200);
        compare(s.length, 7);
        compare(s[0].x, 10);
        compare(s[0].y, 10);
        compare(s[2].x, 210);
        compare(s[3].y, 60);
        compare(s[6].h, 20);
    }

    function test_stops_leave_out_what_is_scrolled_away_or_tiny() {
        var s = W.stops([{ x: 10, y: 10, w: 40, h: 20 }, { x: 10, y: 400, w: 40, h: 20 },
            { x: 100, y: 10, w: 3, h: 3 }, { x: 11, y: 11, w: 40, h: 20 }], 300, 200);
        compare(s.length, 1);
    }

    function test_steps_follow_the_grid() {
        var s = W.stops(grid(), 300, 200);
        compare(W.step(s, -1, "down"), 0);
        compare(W.step(s, 0, "right"), 1);
        compare(W.step(s, 1, "down"), 4);
        compare(W.step(s, 4, "left"), 3);
        compare(W.step(s, 4, "up"), 1);
        // Nothing further that way: it stays.
        compare(W.step(s, 0, "left"), 0);
        compare(W.step(s, 0, "up"), 0);
        // Down from any button of the last row is the slider, and up from it the row above.
        compare(W.step(s, 5, "down"), 6);
        compare(W.step(s, 6, "up"), 4);
    }

    function test_a_slider_is_aimed_at_its_handle() {
        var s = W.stops(grid(), 300, 200);
        compare(W.aim(s[6]).x, 80);
        compare(W.aim(s[0]).x, 50);
        compare(W.nearest(s, 82, 131), 6);
        compare(W.nearest([], 0, 0), -1);
    }

    function test_uqpad_is_told_while_a_panel_is_open() {
        var sent = [];
        PadLink.writer = function (line) { sent.push(JSON.parse(line)); };
        var a = { nav: function (d) { a.got = d; } }, b = { nav: function (d) { b.got = d; } };
        PadLink.openPanel(a);
        PadLink.openPanel(b);
        PadLink.feed('{"ev":"panel","do":"nav","dir":"down"}');
        compare(b.got, "down");
        verify(a.got === undefined);
        PadLink.closePanel(b);
        compare(sent.length, 1);
        PadLink.feed('{"ev":"panel","do":"nav","dir":"up"}');
        compare(a.got, "up");
        PadLink.closePanel(a);
        compare(sent[1].open, false);
        PadLink.writer = null;
    }

    Item {
        id: tapped
        TapHandler {}
    }
    Item {
        id: hovered
        HoverHandler {}
    }

    function test_a_tap_handler_makes_an_item_a_stop() {
        verify(W.tappable(tapped));
        verify(!W.tappable(hovered));
        verify(!W.tappable(null));
    }

    function test_pad_use_holds_the_screen_awake_and_the_guide_reaches_the_shell() {
        var got = [];
        var conn = function (what, verb, dir) { got.push(what + ":" + verb); };
        PadLink.event.connect(conn);
        PadLink.inUse = false;
        PadLink.feed('{"ev":"activity"}');
        verify(PadLink.inUse);
        verify(PadLink.useTimer.running);
        PadLink.feed('{"ev":"guide","do":"show"}');
        PadLink.feed('{"ev":"guide","do":"hide"}');
        compare(got, ["guide:show", "guide:hide"]);
        PadLink.event.disconnect(conn);
        PadLink.linkDown();
        verify(!PadLink.inUse);
    }
}
