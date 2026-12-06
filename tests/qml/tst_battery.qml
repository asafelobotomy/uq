import QtQuick
import QtTest
import "../../shell/logic/battery.js" as B

TestCase {
    name: "battery"

    function test_levels() {
        compare(B.level(50), 0);
        compare(B.level(10), 1);
        compare(B.level(6), 1);
        compare(B.level(5), 2);
        compare(B.level(0), 2);
        compare(B.level(NaN), 0);
        compare(B.level(undefined), 0);
    }

    function test_each_level_warns_once_per_discharge() {
        var s = { warned: 0 };
        var warns = [];
        for (var pct of [30, 11, 10, 9.5, 8, 5, 4, 3]) {
            s = B.step(s.warned, pct, true);
            if (s.warn)
                warns.push([pct, s.warn]);
        }
        compare(warns, [[10, 1], [5, 2]]);
        // A gauge that jumps back a little doesn't warn again.
        s = B.step(s.warned, 11, true);
        compare(s.warn, 0);
        s = B.step(s.warned, 9, true);
        compare(s.warn, 0);
        // Charging re-arms.
        s = B.step(s.warned, 9, false);
        compare(s, { warned: 0, warn: 0 });
        s = B.step(s.warned, 9, true);
        compare(s.warn, 1);
    }

    function test_rearm_after_a_real_rise() {
        var s = B.step(0, 9, true);
        compare(s.warn, 1);
        s = B.step(s.warned, 14, true);
        compare(s.warned, 0);
        s = B.step(s.warned, 10, true);
        compare(s.warn, 1);
    }

    function test_text() {
        compare(B.timeLeft(0), "");
        compare(B.timeLeft(60), "about 1 minute");
        compare(B.timeLeft(25 * 60), "about 25 minutes");
        compare(B.timeLeft(70 * 60), "about 1 hour 10 minutes");
        compare(B.timeLeft(120 * 60), "about 2 hours");
        var w = B.warning(1, 9.6, 1500);
        compare(w.title, "Battery low");
        compare(w.body, "10% left, about 25 minutes. Plug in your charger.");
        compare(w.sound, "battery-low");
        w = B.warning(2, 4, 0);
        compare(w.urgency, "critical");
        compare(w.sound, "battery-caution");
        verify(w.body.indexOf("4% left. Plug in") === 0);
    }
}
