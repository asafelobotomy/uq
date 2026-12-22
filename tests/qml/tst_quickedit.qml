import QtQuick
import QtTest
import "../../shell/logic/quickedit.js" as E

TestCase {
    name: "quickedit"

    function test_moved_parts_come_first_and_the_rest_keep_their_order() {
        compare(E.partsOf("display", []), ["brightness", "night", "theme"]);
        compare(E.partsOf("display", ["theme"]), ["theme", "brightness", "night"]);
        compare(E.partsOf("display", ["vpn", "nonsense", "night"]), ["night", "brightness", "theme"]);
        compare(E.partsOf("nowhere", null), []);
        compare(E.placeOf("theme", []), 2);
        compare(E.placeOf("theme", ["theme"]), 0);
    }
    function test_moving_stays_inside_the_tab() {
        compare(E.moved("night", -1, []), ["night", "brightness", "theme"]);
        compare(E.moved("night", 1, []), ["brightness", "theme", "night"]);
        compare(E.moved("brightness", -1, []), null);
        compare(E.moved("theme", 1, []), null);
        compare(E.moved("nonsense", 1, []), null);
        // Another tab's order is kept.
        compare(E.moved("night", -1, ["vpn", "network", "bluetooth"]),
                ["vpn", "network", "bluetooth", "night", "brightness", "theme"]);
    }
    function test_hiding() {
        compare(E.toggled("vpn", []), ["vpn"]);
        compare(E.toggled("vpn", ["vpn", "night"]), ["night"]);
        compare(E.emptyTabs(["brightness", "night"], false), {});
        compare(E.emptyTabs(["brightness", "night", "theme"], false), { display: true });
        // While arranging, every tab is there, so a part can come back.
        compare(E.emptyTabs(["brightness", "night", "theme"], true), {});
        verify(E.changed([], ["vpn"]));
        verify(!E.changed([], []));
    }
    function test_every_part_has_a_name() {
        for (var tab in E.TABS)
            E.TABS[tab].forEach(function (id) { verify(!!E.NAMES[id], id); });
    }
}
