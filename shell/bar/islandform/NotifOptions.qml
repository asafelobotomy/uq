// Notifications: the latest summary beside the bell. The same setting as Settings > Shell >
// Notifications (notif.show_summary).
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop
    readonly property bool summary: !!Settings.values.notif && Settings.values.notif.show_summary === true

    visible: pop.island === "notif"
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    MenuRow {
        objectName: "notifSummaryRow"
        Layout.fillWidth: true
        text: "Always show the latest summary"
        detail: box.summary ? "On" : "Off"
        Accessible.checkable: true
        Accessible.checked: box.summary
        onActivated: Bridge.call("SetSetting", ["notif.show_summary", !box.summary]).catch(function (e) {
            console.warn("uq[QUICK-001] notification summary: " + e);
        })
    }
    UqText {
        text: "Off, it shows while the pointer is on the island. Never while the screen is shared. Right click the island for Do Not Disturb."
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
}
