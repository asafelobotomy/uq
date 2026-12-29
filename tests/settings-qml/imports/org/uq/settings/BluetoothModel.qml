// Stands in for the app's Bluetooth model: two devices, and the calls the page makes.
import QtQuick

QtObject {
    property bool busy: false
    property string error: ""
    property var calls: []
    property string stateJson: JSON.stringify({
        available: true, notice: null, question: null, display: null,
        adapter: { name: "desk", powered: true, discoverable: false, discovering: false },
        devices: [
            { path: "/dev/1", name: "Headphones", icon: "audio-headset", kind: "Headset", paired: true, connected: false, trusted: false, battery: 80, working: "" },
            { path: "/dev/2", name: "Mouse", icon: "input-mouse", kind: "Mouse", paired: false, connected: false, trusted: false, battery: null, working: "" }
        ]
    })
    function note(what, arg) { calls = calls.concat([[what, arg]]); }
    function refresh() {}
    function scan(on) {}
    function connectDevice(path) { note("connect", path); }
    function pair(path) { note("pair", path); }
}
