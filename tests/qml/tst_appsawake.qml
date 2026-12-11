import QtQuick
import QtTest
import "../../shell/core"

// AppsAwake follows uqd's Inhibit portal list through the bridge's events.
TestCase {
    name: "appsawake"

    // Create the singleton (and its Connections) before any event is sent.
    function init() {
        AppsAwake.apps = [];
    }

    function cleanup() {
        AppsAwake.apps = [];
    }

    function test_changed_event_sets_list() {
        Bridge.event("IdleInhibitorsChanged", { apps: ["org.example.Player", ""] });
        compare(AppsAwake.apps.length, 2);
        verify(AppsAwake.held);
        Bridge.event("IdleInhibitorsChanged", { apps: [] });
        compare(AppsAwake.apps.length, 0);
        verify(!AppsAwake.held);
    }

    function test_bad_data_is_empty() {
        Bridge.event("IdleInhibitorsChanged", { apps: ["a"] });
        verify(AppsAwake.held);
        Bridge.event("IdleInhibitorsChanged", null);
        verify(!AppsAwake.held);
        Bridge.event("IdleInhibitorsChanged", { apps: [1, "b", null] });
        compare(AppsAwake.apps, ["b"]);
    }

    function test_uqd_down_lets_go() {
        Bridge.event("IdleInhibitorsChanged", { apps: ["a"] });
        Bridge.event("UqdDown", {});
        verify(!AppsAwake.held);
    }
}
