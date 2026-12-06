import QtQuick
import QtTest
import "../../shell/logic/escclose.js" as Esc

TestCase {
    name: "escclose"

    readonly property string a: "0x55632dacbbf0"

    function test_mode() {
        compare(Esc.mode(null), "twice");
        compare(Esc.mode({}), "twice");
        compare(Esc.mode({ esc_close: "never" }), "twice");
        compare(Esc.mode({ esc_close: "once" }), "once");
        compare(Esc.mode({ esc_close: "off" }), "off");
    }

    function test_address() {
        compare(Esc.address("custom", "uq-esc:0x55632dacbbf0"), a);
        compare(Esc.address("custom", "uq-esc:55632dacbbf0"), a);
        compare(Esc.address("custom", "uq-mouse:begin"), null);
        compare(Esc.address("custom", "uq-esc:nope"), null);
        compare(Esc.address("activewindowv2", "uq-esc:0x1"), null);
        compare(Esc.address("custom", undefined), null);
    }

    function test_twice_needs_a_second_esc() {
        var r = Esc.press(Esc.idle(), a, 1000, "twice");
        compare(r.action, "wait");
        // The app left it open: the hint shows, and the next Esc in time closes it.
        r = Esc.settle(r.state, a, true, 1250, "twice");
        compare(r.action, "hint");
        compare(r.state.armed, a);
        r = Esc.press(r.state, a, 1250 + Esc.AGAIN - 1, "twice");
        compare(r.action, "close");
        compare(r.state.armed, "");
    }

    function test_twice_too_late_starts_again() {
        var r = Esc.settle(Esc.idle(), a, true, 1000, "twice");
        r = Esc.press(r.state, a, 1000 + Esc.AGAIN + 1, "twice");
        compare(r.action, "wait");
        compare(r.state.armed, "");
    }

    function test_second_esc_on_another_popup_waits() {
        var r = Esc.settle(Esc.idle(), a, true, 1000, "twice");
        r = Esc.press(r.state, "0x1", 1100, "twice");
        compare(r.action, "wait");
    }

    function test_app_closed_it_itself() {
        var r = Esc.press(Esc.idle(), a, 1000, "twice");
        r = Esc.settle(r.state, a, false, 1250, "twice");
        compare(r.action, "none");
        r = Esc.press(Esc.idle(), a, 1000, "once");
        r = Esc.settle(r.state, a, false, 1250, "once");
        compare(r.action, "none");
    }

    function test_once_closes_after_the_wait() {
        var r = Esc.press(Esc.idle(), a, 1000, "once");
        compare(r.action, "wait");
        r = Esc.settle(r.state, a, true, 1250, "once");
        compare(r.action, "close");
    }

    function test_off_does_nothing() {
        compare(Esc.press(Esc.idle(), a, 1000, "off").action, "none");
        compare(Esc.settle(Esc.idle(), a, true, 1000, "off").action, "none");
        compare(Esc.press(Esc.idle(), "", 1000, "twice").action, "none");
    }
}
