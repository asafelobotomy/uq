// The clock: seconds, the date, and the 12- or 24-hour clock.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/shellprefs.js" as ShellPrefs
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop
    readonly property bool h24: ShellPrefs.clock24(Settings.values.shell)

    visible: pop.island === "clock"
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    MenuRow {
        Layout.fillWidth: true
        text: "Show seconds"
        detail: box.pop.opts.seconds === true ? "On" : "Off"
        Accessible.checkable: true
        Accessible.checked: box.pop.opts.seconds === true
        onActivated: BarLayout.setOptions("clock", { seconds: box.pop.opts.seconds !== true, date: box.pop.opts.date || "short" })
    }
    // The same setting as Settings > Date and time; every clock in the bar follows it.
    MenuRow {
        objectName: "clock24Row"
        Layout.fillWidth: true
        text: "24-hour clock"
        detail: box.h24 ? "On" : "Off"
        Accessible.checkable: true
        Accessible.checked: box.h24
        onActivated: Bridge.call("SetSetting", ShellPrefs.clock24Args(!box.h24)).catch(function (e) {
            console.warn("uq[QUICK-001] 12/24-hour clock: " + e);
        })
    }
    UqText {
        text: "Date (Medium and Large)"
        color: Theme.textMuted
    }
    Repeater {
        model: [{ id: "none", name: "No date" }, { id: "short", name: "Short: Fri 13 Nov" },
                { id: "long", name: "Long: Friday 13 November" }]
        delegate: MenuRow {
            required property var modelData
            Layout.fillWidth: true
            text: modelData.name
            detail: (box.pop.opts.date || "short") === modelData.id ? "✓" : ""
            onActivated: BarLayout.setOptions("clock", { seconds: box.pop.opts.seconds === true, date: modelData.id })
        }
    }
}
