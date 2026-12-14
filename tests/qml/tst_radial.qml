import QtQuick
import QtTest
import "../../shell/logic/radial.js" as R

TestCase {
    name: "radial"

    function test_angles_point_at_the_nearest_slot_from_the_top_clockwise() {
        compare(R.indexAt(0, 8), 0);
        compare(R.indexAt(44, 8), 1);
        compare(R.indexAt(90, 8), 2);
        compare(R.indexAt(350, 8), 0);
        compare(R.indexAt(200, 8), 4);
        compare(R.indexAt(-90, 4), 3);
        compare(R.indexAt(10, 0), -1);
    }

    function test_steps_wrap_and_start_at_the_top_or_the_end() {
        compare(R.step(-1, 8, true), 0);
        compare(R.step(-1, 8, false), 7);
        compare(R.step(7, 8, true), 0);
        compare(R.step(0, 8, false), 7);
        compare(R.step(0, 0, true), -1);
    }

    function test_slots_sit_round_the_circle() {
        compare(R.slotXY(0, 4, 100), { x: 0, y: -100 });
        compare(R.slotXY(1, 4, 100), { x: 100, y: 0 });
        compare(R.slotXY(2, 4, 100), { x: 0, y: 100 });
    }

    function test_the_pointer_aims_only_away_from_the_middle() {
        var p = R.pointAt(50, 0, 30);
        compare(Math.round(p.angle), 90);
        verify(p.out);
        verify(!R.pointAt(5, 5, 30).out);
    }

    function test_number_keys_pick_slots() {
        compare(R.indexOfDigit("1", 8), 0);
        compare(R.indexOfDigit("8", 8), 7);
        compare(R.indexOfDigit("9", 8), -1);
        compare(R.indexOfDigit("0", 12), 9);
        compare(R.indexOfDigit("a", 8), -1);
    }

    function test_items_from_uqpad_are_checked() {
        var got = R.clean([
            { id: "appmenu", kind: "shell", arg: "appmenu", label: "App menu", icon: "x" },
            { id: "bad", kind: "rm", arg: "-rf" },
            null,
            { id: "shot", kind: "exec", arg: ["uq-screenshot", "print"] }
        ]);
        compare(got.length, 2);
        compare(got[1].id, "shot");
        compare(R.clean("nope").length, 0);
        compare(R.FALLBACK.length, 8);
    }
}
