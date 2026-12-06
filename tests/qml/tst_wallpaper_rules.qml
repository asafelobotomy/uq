import QtQuick
import QtTest
import "../../shell/logic/wallpaper-rules.js" as R

TestCase {
    name: "wallpaperRules"

    // 2026-12-06 is a Sunday.
    function at(y, mo, d, h, mi) {
        return new Date(y, mo - 1, d, h, mi, 0);
    }
    function ctx(date, extra) {
        return Object.assign({ now: date, dark: false, battery: false, dnd: false }, extra || {});
    }

    function test_time_windows_wrap_midnight() {
        var night = { time_from: "21:00", time_to: "06:00", image: "/n.jpg" };
        verify(R.matches(night, ctx(at(2026, 12, 6, 23, 0))));
        verify(R.matches(night, ctx(at(2026, 12, 6, 5, 59))));
        verify(!R.matches(night, ctx(at(2026, 12, 6, 6, 0))));
        verify(R.matches(night, ctx(at(2026, 12, 6, 21, 0))));
        var day = { time_from: "09:00", time_to: "17:00", image: "/d.jpg" };
        verify(R.matches(day, ctx(at(2026, 12, 6, 9, 0))));
        verify(!R.matches(day, ctx(at(2026, 12, 6, 17, 0))));
    }

    function test_dates_include_both_ends_and_wrap_the_year() {
        var winter = { date_from: "12-01", date_to: "02-28", folder: "/w" };
        verify(R.matches(winter, ctx(at(2026, 12, 1, 0, 0))));
        verify(R.matches(winter, ctx(at(2027, 1, 15, 12, 0))));
        verify(R.matches(winter, ctx(at(2027, 2, 28, 12, 0))));
        verify(!R.matches(winter, ctx(at(2027, 3, 1, 12, 0))));
        var bday = { date_from: "07-14", date_to: "07-14", image: "/b.jpg" };
        verify(R.matches(bday, ctx(at(2027, 7, 14, 8, 0))));
        verify(!R.matches(bday, ctx(at(2027, 7, 15, 8, 0))));
    }

    function test_days_and_states() {
        var weekend = { days: [6, 7], image: "/w.jpg" };
        verify(R.matches(weekend, ctx(at(2026, 12, 6, 12, 0))));   // Sunday
        verify(!R.matches(weekend, ctx(at(2026, 12, 7, 12, 0))));  // Monday
        verify(R.matches({ state: "dark", image: "/a" }, ctx(at(2026, 12, 6, 1, 0), { dark: true })));
        verify(!R.matches({ state: "light", image: "/a" }, ctx(at(2026, 12, 6, 1, 0), { dark: true })));
        verify(R.matches({ state: "battery", image: "/a" }, ctx(at(2026, 12, 6, 1, 0), { battery: true })));
        verify(R.matches({ state: "plugged", image: "/a" }, ctx(at(2026, 12, 6, 1, 0))));
        verify(R.matches({ state: "dnd", image: "/a" }, ctx(at(2026, 12, 6, 1, 0), { dnd: true })));
        verify(!R.matches({ state: "raining", image: "/a" }, ctx(at(2026, 12, 6, 1, 0))));
        verify(!R.matches({ image: "/a" }, ctx(at(2026, 12, 6, 1, 0))));
    }

    function test_every_condition_must_hold() {
        var r = { days: [1, 2, 3, 4, 5], time_from: "09:00", time_to: "17:00", state: "plugged", image: "/work.jpg" };
        verify(R.matches(r, ctx(at(2026, 12, 7, 10, 0))));
        verify(!R.matches(r, ctx(at(2026, 12, 7, 10, 0), { battery: true })));
        verify(!R.matches(r, ctx(at(2026, 12, 6, 10, 0))));
    }

    function test_first_matching_rule_wins_else_the_entry() {
        var e = { folder: "/all", rules: [
            { state: "dnd", image: "/calm.jpg" },
            { time_from: "21:00", time_to: "06:00", folder: "/night" },
            { state: "dark", folder: "/dark" }
        ] };
        compare(R.activeTarget(e, ctx(at(2026, 12, 6, 22, 0), { dark: true })), { image: "", folder: "/night", rule: 1 });
        compare(R.activeTarget(e, ctx(at(2026, 12, 6, 22, 0), { dnd: true })), { image: "/calm.jpg", folder: "", rule: 0 });
        compare(R.activeTarget(e, ctx(at(2026, 12, 6, 12, 0), { dark: true })), { image: "", folder: "/dark", rule: 2 });
        compare(R.activeTarget(e, ctx(at(2026, 12, 6, 12, 0))), { image: "", folder: "/all", rule: -1 });
        compare(R.activeTarget(null, ctx(at(2026, 12, 6, 12, 0))), { image: "", folder: "", rule: -1 });
        // A rule without a picture is skipped.
        compare(R.activeTarget({ image: "/x", rules: [{ state: "light" }] }, ctx(at(2026, 12, 6, 12, 0))).rule, -1);
    }

    function test_clock_and_events() {
        verify(!R.needsClock({ rules: [{ state: "dark", image: "/a" }] }));
        verify(R.needsClock({ rules: [{ days: [1], image: "/a" }] }));
        verify(R.needsClock({ rules: [{ date_from: "01-01", date_to: "01-02", image: "/a" }] }));
        verify(R.changesOn({ change_on: ["wake", "lock"] }, "lock"));
        verify(!R.changesOn({ change_on: ["wake"] }, "login"));
        verify(!R.changesOn({}, "wake"));
        compare(R.msToMinute(120000), 60000);
        compare(R.msToMinute(125000), 55000);
    }

    function test_order_is_a_permutation_and_seeded_shuffles_agree() {
        compare(R.order(4, false, null), [0, 1, 2, 3]);
        var a = R.order(20, true, 42), b = R.order(20, true, 42);
        compare(a, b);
        compare(a.slice().sort(function (x, y) { return x - y; }), R.order(20, false, null));
        verify(JSON.stringify(a) !== JSON.stringify(R.order(20, false, null)));
        compare(R.order(0, true, 1), []);
        compare(R.order(15, true, null).length, 15);
    }
}
