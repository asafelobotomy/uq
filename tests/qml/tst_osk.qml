import QtQuick
import QtTest
import "../../shell/osk"
import "../../shell/logic/osk.js" as K

// An Item around the TestCase: a TestCase is not shown, and a key needs to be to take a click.
Item {
    id: stage
    width: 400
    height: 200

    TestCase {
        id: tc
        name: "osk"
        when: windowShown

        // What the shell would have sent to uqpad.
        property var sent: []

        function init() {
            sent = [];
            PadLink.writer = function (line) { tc.sent.push(JSON.parse(line)); };
            OskState.locked = false;
            OskState.hide();
            OskState.signs = false;
            OskState.shift = 0;
            OskState.cursor = { row: 2, col: 5 };
            sent = [];
        }

        function labels(row) { return row.map(function (k) { return k.label; }).join(" "); }

        function test_every_row_is_twelve_units_wide() {
            [{ signs: false, shift: 0 }, { signs: false, shift: 1 }, { signs: true, shift: 0 }].forEach(function (s) {
                K.rows(s).forEach(function (row) {
                    var w = row.reduce(function (a, k) { return a + k.w; }, 0);
                    compare(w, K.UNITS);
                });
            });
        }

        function test_shift_shows_capitals_and_upper_signs() {
            compare(labels(K.rows({ signs: false, shift: 0 })[1]), "Tab q w e r t y u i o p Del");
            compare(labels(K.rows({ signs: false, shift: 1 })[1]), "Tab Q W E R T Y U I O P Del");
            compare(labels(K.rows({ signs: false, shift: 2 })[0]), "Esc ! @ # $ % ^ & * ( ) ⌫");
            // The signs layer has one face only.
            compare(labels(K.rows({ signs: true, shift: 1 })[2]), "⇧ - _ = + : ; \" £ € ¥ ⏎");
            compare(K.rows({ signs: true })[3][0].label, "ABC");
        }

        function test_key_ids_are_unique_in_a_layer() {
            [false, true].forEach(function (signs) {
                var seen = {};
                K.rows({ signs: signs, shift: 0 }).forEach(function (row) {
                    row.forEach(function (k) {
                        verify(!seen[k.id], "twice: " + k.id);
                        seen[k.id] = true;
                    });
                });
            });
        }

        function test_the_highlight_moves_and_wraps() {
            var l = K.rows({});
            compare(K.move(l, { row: 1, col: 1 }, "right"), { row: 1, col: 2 });
            compare(K.move(l, { row: 1, col: 0 }, "left"), { row: 1, col: 11 });
            compare(K.move(l, { row: 0, col: 5 }, "up"), { row: 4, col: 3 }, "from 5 up, round to the space bar under it");
            compare(K.move(l, { row: 4, col: 3 }, "down").row, 0);
            // Down from "v" lands on the space bar, from "c" on Alt, and from the last column on
            // the right arrow.
            compare(K.move(l, { row: 3, col: 4 }, "down"), { row: 4, col: 3 });
            compare(K.move(l, { row: 3, col: 3 }, "down"), { row: 4, col: 2 });
            compare(K.move(l, { row: 3, col: 11 }, "down"), { row: 4, col: 6 });
            compare(K.move(l, { row: 3, col: 0 }, "down"), { row: 4, col: 0 });
            // Up from the space bar goes to the key over its middle.
            compare(K.at(l, K.move(l, { row: 4, col: 3 }, "up")).label, "n");
            compare(K.move(l, { row: 9, col: 99 }, "sideways"), { row: 4, col: 6 }, "a stale position is brought inside");
        }

        function test_pressing_a_letter_sends_it_and_drops_one_shot_shift() {
            var key = K.rows({ shift: 1 })[1][1];
            var r = K.press(key, { signs: false, shift: 1, mods: [] });
            compare(r.send, { cmd: "key", key: "Q", mods: [] });
            compare(r.state.shift, 0);
            compare(K.press(key, { signs: false, shift: 2, mods: [] }).state.shift, 2, "caps lock stays");
        }

        function test_modifiers_wait_for_the_next_key() {
            var l = K.rows({});
            var ctrl = l[4][0], c = l[3][3];
            var r = K.press(ctrl, { signs: false, shift: 0, mods: [] });
            compare(r.send, null);
            compare(r.state.mods, ["ctrl"]);
            var typed = K.press(c, r.state);
            compare(typed.send, { cmd: "key", key: "c", mods: ["ctrl"] });
            compare(typed.state.mods, []);
            compare(K.press(ctrl, r.state).state.mods, [], "a second tap lets go");
        }

        function test_shift_and_a_named_key_is_shift_plus_it() {
            var tab = K.rows({})[1][0];
            compare(K.press(tab, { signs: false, shift: 1, mods: [] }).send, { cmd: "key", key: "Tab", mods: ["shift"] });
        }

        function test_shift_cycles_and_the_layer_key_flips() {
            var l = K.rows({});
            var s = K.press(l[2][0], { signs: false, shift: 0, mods: [] }).state;
            compare(s.shift, 1);
            s = K.press(l[2][0], s).state;
            compare(s.shift, 2);
            compare(K.press(l[2][0], s).state.shift, 0);
            compare(K.press(l[3][0], s).state.signs, true);
        }

        function test_the_card_stays_on_the_screen() {
            compare(K.clampPos(-50, 9999, 700, 300, 1280, 720, 12), { x: 12, y: 408 });
            compare(K.clampPos(300, 200, 700, 300, 1280, 720, 12), { x: 300, y: 200 });
        }

        function test_bar_stops_skip_catch_alls_and_doubles() {
            var stops = K.barStops([
                { x: 0, y: 0, w: 1280, h: 36 },     // the bar's own right-click area
                { x: 1000, y: 4, w: 200, h: 28 },   // an island's area, behind its two buttons
                { x: 1010, y: 6, w: 26, h: 24 },
                { x: 1050, y: 6, w: 26, h: 24 },
                { x: 20, y: 4, w: 120, h: 28 },
                { x: 21, y: 5, w: 118, h: 26 },     // the same spot again
                { x: 500, y: 10, w: 2, h: 2 }       // too small to be a button
            ]);
            compare(stops.map(function (s) { return s.x; }), [20, 1010, 1050]);
        }

        function test_bar_steps_wrap() {
            compare(K.barStep(0, 3, "right"), 1);
            compare(K.barStep(2, 3, "right"), 0);
            compare(K.barStep(0, 3, "left"), 2);
            compare(K.barStep(-1, 3, "left"), 2);
            compare(K.barStep(0, 0, "right"), -1);
        }

        function test_state_holds_a_key_until_release() {
            OskState.show();
            compare(sent, [{ cmd: "osk", open: true }]);
            var a = OskState.layout[2][1];
            OskState.press(a);
            compare(OskState.held, "c:a");
            compare(sent[1], { cmd: "key", key: "a", mods: [], state: "down" });
            OskState.release();
            compare(sent[2], { cmd: "key", key: "a", mods: [], state: "up" });
            compare(OskState.held, "");
            OskState.release();
            compare(sent.length, 3, "nothing held, nothing sent");
        }

        function test_state_keeps_the_capital_lit_until_its_key_comes_up() {
            OskState.show();
            OskState.press(OskState.layout[2][0]);
            compare(OskState.shift, 1);
            compare(OskState.layout[1][1].label, "Q");
            OskState.press(OskState.layout[1][1]);
            compare(OskState.shift, 1, "still held");
            OskState.release();
            compare(OskState.shift, 0);
            compare(sent[sent.length - 1], { cmd: "key", key: "Q", mods: [], state: "up" });
        }

        function test_the_controller_moves_and_presses_through_the_link() {
            PadLink.feed('{"ev":"osk","do":"toggle"}');
            verify(OskState.open);
            // The first move only shows the highlight where it is.
            PadLink.feed('{"ev":"osk","do":"nav","dir":"right"}');
            verify(OskState.cursorShown);
            compare(OskState.cursor, { row: 2, col: 5 });
            PadLink.feed('{"ev":"osk","do":"nav","dir":"right"}');
            compare(OskState.cursor, { row: 2, col: 6 });
            PadLink.feed('{"ev":"osk","do":"press"}');
            compare(OskState.held, "c:h");
            PadLink.feed('{"ev":"osk","do":"release"}');
            PadLink.feed('{"ev":"osk","do":"layer"}');
            verify(OskState.signs);
            PadLink.feed('{"ev":"osk","do":"close"}');
            verify(!OskState.open);
            compare(sent[sent.length - 1], { cmd: "osk", open: false });
        }

        function test_a_text_field_brings_it_up_and_takes_it_away() {
            PadLink.feed('{"ev":"osk","do":"auto-show"}');
            verify(OskState.open && OskState.auto);
            PadLink.feed('{"ev":"osk","do":"auto-hide"}');
            verify(!OskState.open && !OskState.auto);
            // Opened by hand: a field letting go leaves it up.
            OskState.show();
            PadLink.feed('{"ev":"osk","do":"auto-show"}');
            verify(!OskState.auto);
            PadLink.feed('{"ev":"osk","do":"auto-hide"}');
            verify(OskState.open);
            // Not while the session is locked.
            OskState.hide();
            OskState.locked = true;
            PadLink.feed('{"ev":"osk","do":"auto-show"}');
            verify(!OskState.open && !OskState.auto);
        }

        function test_the_controllers_shift_trigger_holds_capitals() {
            OskState.show();
            PadLink.feed('{"ev":"osk","do":"shift","dir":"on"}');
            compare(OskState.layout[1][1].label, "Q");
            OskState.press(OskState.layout[1][1]);
            OskState.release();
            compare(sent[sent.length - 1], { cmd: "key", key: "Q", mods: [], state: "up" });
            compare(OskState.layout[1][1].label, "Q", "still held");
            compare(OskState.shift, 0, "the keyboard's own Shift was never touched");
            PadLink.feed('{"ev":"osk","do":"shift","dir":"off"}');
            compare(OskState.layout[1][1].label, "q");
        }

        function test_closing_lets_go_of_a_held_key() {
            OskState.show();
            OskState.press(OskState.layout[0][11]);
            OskState.hide();
            compare(sent[sent.length - 2], { cmd: "key", key: "BackSpace", mods: [], state: "up" });
            compare(sent[sent.length - 1], { cmd: "osk", open: false });
        }

        function test_it_stays_shut_while_locked() {
            OskState.locked = true;
            OskState.show();
            verify(!OskState.open);
            PadLink.feed('{"ev":"osk","do":"toggle"}');
            verify(!OskState.open);
        }

        function test_link_reports_pause_changes_but_not_the_first_state() {
            var n = 0;
            var count = function () { n++; };
            PadLink.pauseChanged.connect(count);
            PadLink.linkUp();
            PadLink.feed('{"ok":true,"paused":true,"why":"game","game":"steam_app_1","pads":["Pad"]}');
            compare(n, 0);
            compare(PadLink.why, "game");
            compare(PadLink.pads, ["Pad"]);
            PadLink.feed('{"ev":"state","paused":false,"why":null,"pads":["Pad"]}');
            compare(n, 1);
            compare(PadLink.why, "");
            PadLink.feed("not json");
            PadLink.feed('{"ev":"state","paused":false,"pads":[]}');
            compare(n, 1);
            PadLink.pauseChanged.disconnect(count);
        }

        Component {
            id: keyComp
            OskKey {}
        }

        function test_a_key_reports_press_and_release() {
            var k = createTemporaryObject(keyComp, stage, { spec: K.rows({})[1][1], unit: 48 });
            verify(k);
            var downs = 0, ups = 0;
            k.pressed.connect(function () { downs++; });
            k.released.connect(function () { ups++; });
            mousePress(k, 5, 5);
            compare([downs, ups], [1, 0]);
            mouseRelease(k, 5, 5);
            compare([downs, ups], [1, 1]);
            compare(k.Accessible.name, "q");
        }

        function test_the_accessibility_switch_shows_and_hides_it() {
            OskState.values = { a11y: { screen_keyboard: true } };
            verify(OskState.open);
            // Put away for now; the switch going off and on brings it back.
            OskState.hide();
            verify(!OskState.open);
            OskState.values = { a11y: { screen_keyboard: false } };
            OskState.values = { a11y: { screen_keyboard: true } };
            verify(OskState.open);
            OskState.values = {};
            verify(!OskState.open);
        }
    }
}
