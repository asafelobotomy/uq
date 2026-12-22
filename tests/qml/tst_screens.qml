import QtQuick
import QtTest
import "../../shell/logic/screens.js" as S

TestCase {
    name: "screens"

    readonly property var list: [
        { id: "A:One:1", label: "One", output: "DP-1", bus: 5, percent: 40 },
        { id: "B:Two:2", label: "Two", output: "HDMI-A-1", bus: 7, percent: 80 }
    ]

    function test_parse_keeps_only_monitors_that_are_on_and_answered() {
        const text = JSON.stringify({ tool: true, screens: [
            { id: "A:One:1", label: "One", output: "DP-1", bus: 5, on: true, percent: 40 },
            { id: "B:Two:2", label: "Two", output: null, bus: 7, on: false, percent: null },
            { id: "C:Three:3", label: "Three", output: null, bus: 8, on: true, percent: null }
        ] });
        compare(S.parse(text), [list[0]]);
        compare(S.parse("nonsense"), []);
        compare(S.parse("null"), []);
    }
    function test_args() {
        compare(S.setArgs(list[0], 55.4), ["uqctl", "brightness", "55%", "--screen", "A:One:1", "--bus", "5"]);
        compare(S.setArgs(list[0], 140)[2], "100%");
        compare(S.withPercent(list, "B:Two:2", -5)[1].percent, 0);
    }
    function test_a_key_changes_every_linked_screen_or_the_one_in_use() {
        compare(S.keyTargets(list, true, true, "DP-1"), { panel: true, ids: ["A:One:1", "B:Two:2"] });
        compare(S.keyTargets(list, false, true, "HDMI-A-1"), { panel: false, ids: ["B:Two:2"] });
        compare(S.keyTargets(list, false, true, "eDP-1"), { panel: true, ids: [] });
        compare(S.keyTargets(list, false, false, "DP-9"), { panel: false, ids: ["A:One:1", "B:Two:2"] });
        compare(S.keyTargets([], true, true, "eDP-1"), { panel: true, ids: [] });
    }
    function test_the_linked_slider_shows_the_panel_first() {
        compare(S.together(list, true, 65), 65);
        compare(S.together(list, false, 0), 40);
        compare(S.together([], false, 0), 0);
    }
}
