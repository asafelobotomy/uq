import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../../core"

// The VPN lock's dropdown: whether a VPN is up, then its name, type, server, addresses and where
// the internet sees the computer (rows from net.js vpnRows). Every value is untrusted and only
// reaches UqText.
ColumnLayout {
    id: details

    property string icon: ""
    property int iconSize: 18
    property bool active: false
    // [{label, value}]
    property var rows: []
    // privacy.public_ip_lookup is on.
    property bool ipLookupOn: true

    spacing: Theme.gapIn
    width: Theme.fontSize * 24

    RowLayout {
        spacing: Theme.gapIn
        IconImage {
            implicitSize: details.iconSize
            Layout.preferredWidth: details.iconSize
            Layout.preferredHeight: details.iconSize
            source: Quickshell.iconPath(details.icon, true)
        }
        UqText {
            text: details.active ? "VPN connected" : "No VPN"
            baseBold: true
            Layout.fillWidth: true
        }
    }
    GridLayout {
        columns: 2
        columnSpacing: Theme.gapIn * 2
        rowSpacing: 2
        Layout.fillWidth: true
        Repeater {
            model: details.rows
            delegate: UqText {
                required property var modelData
                required property int index
                Layout.row: index
                Layout.column: 0
                text: modelData.label
                color: Theme.textMuted
            }
        }
        Repeater {
            model: details.rows
            delegate: UqText {
                required property var modelData
                required property int index
                Layout.row: index
                Layout.column: 1
                Layout.fillWidth: true
                text: modelData.value
                baseFamily: modelData.label.indexOf("address") >= 0 ? Theme.fontMono : Theme.fontUi
            }
        }
    }
    UqText {
        visible: Bridge.sharing
        text: "Where you connect from is hidden while the screen is shared."
        color: Theme.textMuted
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    UqText {
        visible: !Bridge.sharing && !details.ipLookupOn
        text: "Turn on \"Look up my public IP address online\" in Settings to see where you appear to be."
        color: Theme.textMuted
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
}
