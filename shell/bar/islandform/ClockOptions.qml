// The clock: its style, seconds, the date, and the 12- or 24-hour clock.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/shellprefs.js" as ShellPrefs
import "../../logic/clockface.js" as Face
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop
    readonly property bool h24: ShellPrefs.clock24(Settings.values.shell)
    readonly property string style: Face.style(pop.opts)

    // Save the clock's options with `change` laid over them.
    function save(change) {
        var o = { seconds: pop.opts.seconds === true, date: pop.opts.date || "short", style: box.style };
        if (Array.isArray(pop.opts.calendars))
            o.calendars = pop.opts.calendars;
        for (var k in change)
            o[k] = change[k];
        BarLayout.setOptions("clock", o);
    }

    visible: pop.island === "clock"
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    UqText {
        text: "Style"
        color: Theme.textMuted
    }
    Repeater {
        model: box.visible ? Face.STYLES : []
        delegate: MenuRow {
            required property var modelData
            objectName: "clockStyle-" + modelData.id
            Layout.fillWidth: true
            text: modelData.name
            chosen: box.style === modelData.id
            Accessible.checkable: true
            Accessible.checked: box.style === modelData.id
            onActivated: box.save({ style: modelData.id })
        }
    }
    MenuRow {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        text: "Show seconds"
        detail: box.pop.opts.seconds === true ? "On" : "Off"
        Accessible.checkable: true
        Accessible.checked: box.pop.opts.seconds === true
        onActivated: box.save({ seconds: box.pop.opts.seconds !== true })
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
            chosen: (box.pop.opts.date || "short") === modelData.id
            onActivated: box.save({ date: modelData.id })
        }
    }
}
