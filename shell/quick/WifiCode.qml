import QtQuick
import QtQuick.Layouts
import "../core"

// "Share this Wi-Fi": a QR code a phone's camera joins the network with, for the network this
// computer is on or the hotspot it gives out (the bridge's WifiCodes). It is asked for only when
// pressed, forgotten when quick settings closes, and not shown while the screen is shared: it
// holds the password. Imports only core, so qmltestrunner can load it.
ColumnLayout {
    id: root

    property var bridge: Bridge
    property bool open: false
    // [{name, hotspot, rows | error}], or null while it is on its way.
    property var codes: null
    property string problem: ""

    spacing: Theme.gapIn

    function wipe() {
        open = false;
        codes = null;
        problem = "";
    }
    function toggle() {
        if (open) {
            wipe();
            return;
        }
        open = true;
        bridge.call("WifiCodes", []).then(function (v) {
            if (root.open)
                root.codes = Array.isArray(v) ? v : [];
        }).catch(function (e) {
            if (root.open)
                root.problem = "The code couldn't be made: " + e;
        });
    }

    UqChip {
        objectName: "share"
        Layout.fillWidth: true
        label: root.open ? "Hide the code" : "Share this Wi-Fi…"
        said: root.open ? "Hide the Wi-Fi code" : "Share this Wi-Fi with a code to scan"
        onActivated: root.toggle()
    }
    UqText {
        objectName: "note"
        visible: root.open && text !== ""
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: Theme.textMuted
        text: root.problem !== "" ? root.problem
            : root.bridge.sharing ? "Not shown while your screen is shared: the code holds the password."
            : root.codes === null ? "Making the code…"
            : root.codes.length === 0 ? "This computer isn't on a Wi-Fi network." : ""
    }
    Repeater {
        model: root.open && !root.bridge.sharing && root.codes ? root.codes : []
        delegate: ColumnLayout {
            id: one
            required property var modelData
            readonly property var rows: modelData.rows || []
            Layout.fillWidth: true
            spacing: Theme.gapIn
            // Dark on light whatever the theme: cameras expect it, with a light border.
            Rectangle {
                objectName: "code"
                visible: one.rows.length > 0
                Layout.alignment: Qt.AlignHCenter
                readonly property int square: Math.max(3, Math.floor(200 / (one.rows.length + 8)))
                implicitWidth: square * (one.rows.length + 8)
                implicitHeight: implicitWidth
                radius: Theme.radiusInner
                color: "#ffffff"
                Accessible.role: Accessible.Graphic
                Accessible.name: "Code to join " + one.modelData.name
                Canvas {
                    anchors.fill: parent
                    onPaint: {
                        var c = getContext("2d"), s = parent.square;
                        c.reset();
                        c.fillStyle = "#000000";
                        one.rows.forEach(function (row, y) {
                            for (var x = 0; x < row.length; x++)
                                if (row[x] === "1")
                                    c.fillRect((x + 4) * s, (y + 4) * s, s, s);
                        });
                    }
                }
            }
            UqText {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                text: one.modelData.error
                    ? one.modelData.name + " can't be shared: " + one.modelData.error + "."
                    : "Point a phone's camera here to join " + one.modelData.name + (one.modelData.hotspot ? " (this computer's hotspot)" : "")
                color: Theme.textMuted
            }
        }
    }
}
