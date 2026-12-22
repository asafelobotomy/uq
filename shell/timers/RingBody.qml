pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/shellprefs.js" as ShellPrefs
import "../logic/timers.js" as T

// What rings, with Stop and "5 more minutes" for each. Pure QML for the tests; RingCard.qml is
// its window. From the keyboard, the same buttons are in the clock's popup (Super+B, then the
// clock), and `uqctl timer stop` works too.
Rectangle {
    id: root

    property var entries: []
    readonly property bool h24: ShellPrefs.clock24(Settings.values.shell)
    signal changed(string id, string what)

    implicitWidth: Theme.fontSize * 26
    implicitHeight: rows.implicitHeight + Theme.gapOut * 2
    radius: Theme.radius
    color: Theme.surface
    border.color: Theme.accent
    border.width: Math.max(2, Theme.borderWidth)
    Accessible.role: Accessible.AlertMessage
    Accessible.name: entries.map(e => T.title(e)).join(", ") + (entries.length === 1 ? " is ringing" : " are ringing")

    ColumnLayout {
        id: rows
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: Theme.gapOut }
        spacing: Theme.gapIn * 2

        Repeater {
            model: root.entries
            delegate: RowLayout {
                id: row
                required property var modelData
                Layout.fillWidth: true
                spacing: Theme.gapIn
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0
                    UqText {
                        Layout.fillWidth: true
                        text: T.title(row.modelData)
                        baseBold: true
                        elide: Text.ElideRight
                    }
                    UqText {
                        Layout.fillWidth: true
                        text: T.isTimer(row.modelData) ? "Time's up" : T.clock(row.modelData.time, root.h24)
                        color: Theme.textMuted
                    }
                }
                UqChip {
                    objectName: "snooze"
                    label: "5 more minutes"
                    onActivated: root.changed(row.modelData.id, "snooze")
                }
                UqChip {
                    objectName: "stop"
                    label: "Stop"
                    selected: true
                    onActivated: root.changed(row.modelData.id, "stop")
                }
            }
        }
    }
}
