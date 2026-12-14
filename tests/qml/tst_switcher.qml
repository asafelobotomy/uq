import QtQuick
import QtTest
import "../../shell/logic/switcher.js" as S

TestCase {
    name: "switcher"

    function win(addr, history, extra) {
        var w = { address: addr, title: addr, cls: "app", ws: 1, wsName: "1", history: history, minimised: false };
        for (var k in (extra || {}))
            w[k] = extra[k];
        return w;
    }

    function test_most_recently_used_first_minimised_last_scratchpad_out() {
        var got = S.order([
            win("0xc", 2), win("0xa", 0), win("0xmin", 1, { minimised: true, wsName: "special:minimized" }),
            win("0xpad", 3, { wsName: "special:magic" }), win("0xb", 1), win("0xnew", -1)
        ]).map(function (w) { return w.address; });
        compare(got, ["0xa", "0xb", "0xc", "0xnew", "0xmin"]);
    }

    function test_alt_tab_starts_on_the_window_before_and_shift_on_the_last() {
        compare(S.start(0, false), -1);
        compare(S.start(1, false), 0);
        compare(S.start(4, false), 1);
        compare(S.start(4, true), 3);
    }

    function test_steps_wrap_and_arrows_follow_the_grid() {
        compare(S.step(3, 4, "next"), 0);
        compare(S.step(0, 4, "prev"), 3);
        // Two rows of three: 0 1 2 / 3 4.
        compare(S.step(1, 5, "down", 3), 4);
        compare(S.step(2, 5, "down", 3), 2);
        compare(S.step(4, 5, "up", 3), 1);
        compare(S.step(0, 5, "up", 3), 3);
        compare(S.step(2, 5, "up", 3), 2);
        compare(S.step(-1, 5, "right", 3), 1);
    }

    function test_an_alt_release_that_overtook_the_shortcut_still_switches() {
        verify(S.altAlreadyUp(1100, 1000, 250));
        verify(!S.altAlreadyUp(1300, 1000, 250), "an old release is someone else's");
        verify(!S.altAlreadyUp(1000, 0, 250), "no release waiting");
        verify(!S.altAlreadyUp(900, 1000, 250));
    }

    function test_labels() {
        compare(S.label({ title: "  ", cls: "kyko" }), "kyko");
        compare(S.where({ minimised: true }), "Minimised");
        compare(S.where({ ws: 3 }), "Workspace 3");
    }
}
