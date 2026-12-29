// Stands in for the app's printers model: one printer, and the calls the page makes.
import QtQuick

QtObject {
    property bool busy: false
    property string error: ""
    property var calls: []
    property string stateJson: JSON.stringify({
        available: true, notice: null, found: null, looking: false,
        printers: [{ name: "office", info: "Office", state: "idle", status: "Ready", accepting: true, problems: [], message: "",
            connection: "Network", location: "", model: "", jobs: [], "default": false }]
    })
    function note(what, arg) { calls = calls.concat([[what, arg]]); }
    function refresh() {}
    function look() {}
    function testPage(name) { note("test", name); }
    function pause(name) { note("pause", name); }
}
