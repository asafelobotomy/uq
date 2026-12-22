import QtQuick
import QtTest
import "../../apps/uq-settings/qml/pages/problems/problems.js" as Words

// The words on the Problems page.
TestCase {
    name: "problemsWords"

    readonly property var now: new Date(2026, 5, 15, 12, 0, 0)
    function at(day, hour, minute) {
        return new Date(2026, 5, day, hour, minute, 0).getTime() / 1000;
    }

    function test_times() {
        compare(Words.when(at(15, 9, 5), now), "Today, 09:05");
        compare(Words.when(at(14, 23, 10), now), "Yesterday, 23:10");
        verify(Words.when(at(2, 8, 0), now).endsWith(", 08:00"));
        compare(Words.timesText({ time: at(15, 9, 5), first: at(14, 9, 5), count: 1 }, now), "Today, 09:05");
        compare(Words.timesText({ time: at(15, 9, 5), first: at(14, 9, 5), count: 3 }, now),
            "3 times, last today, 09:05 (first yesterday, 09:05)");
    }

    function test_a_problem_with_an_app_names_it() {
        const p = { code: "SYS-003", source: "game", title: "An app was closed" };
        compare(Words.titleOf(p), "game was closed because memory ran out");
        p.code = "CRASH-006";
        compare(Words.titleOf(p), "game crashed");
        compare(Words.titleOf({ code: "SYS-010", source: "notifd", title: "x" }), "Notifications kept stopping");
        compare(Words.titleOf({ code: "HYPR-001", source: "uqd", title: "Refused" }), "Refused");
        compare(Words.titleOf({ code: "NEW-001", source: "x", title: "" }), "NEW-001");
    }

    function test_words() {
        compare(Words.sourceName("computer"), "this computer");
        compare(Words.sourceName("reelo"), "reelo");
        compare(Words.plain("run `uqctl log`"), "run uqctl log");
        compare(Words.plain(undefined), "");
        compare(Words.hiddenText(1), "1 problem hidden");
        compare(Words.hiddenText(4), "4 problems hidden");
    }
}
