import QtQuick
import QtQuick.Layouts
import "../../../core"
import "../../../logic/calendar.js" as C

// One day's events in the clock's popup, from the subscribed calendars, and the way to add one.
ColumnLayout {
    id: root

    /// The day shown, as C.key() writes it, and the real today.
    required property string day
    required property string today
    /// Qt date and time formats.
    required property string dateFormat
    required property string timeFormat
    /// How many calendars are chosen.
    property int calendars: 0
    readonly property var all: C.on(C.events(Bridge.calendar), day)
    readonly property int most: 5
    signal editCalendars()

    spacing: Theme.gapIn / 2

    UqText {
        visible: root.calendars > 0
        text: root.day === root.today ? "Today" : Qt.formatDate(C.day(root.day), root.dateFormat)
        baseBold: true
    }
    UqText {
        visible: root.calendars > 0 && root.all.length === 0
        text: Bridge.calendar === null ? "Reading your calendars…" : "Nothing on"
        color: Theme.textMuted
    }
    Repeater {
        model: root.all.slice(0, root.most)
        delegate: RowLayout {
            id: row
            objectName: "dayEvent"
            required property var modelData
            Layout.fillWidth: true
            spacing: Theme.gapIn
            Accessible.role: Accessible.StaticText
            Accessible.name: when.text + ", " + modelData.title
            Rectangle {
                Layout.fillHeight: true
                implicitWidth: 3
                radius: 1.5
                color: Theme.accent
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                UqText {
                    Layout.fillWidth: true
                    text: row.modelData.title
                    elide: Text.ElideRight
                }
                UqText {
                    id: when
                    Layout.fillWidth: true
                    text: C.when(row.modelData, root.day, root.timeFormat)
                        + (row.modelData.place ? ", " + row.modelData.place : "")
                    color: Theme.textMuted
                    elide: Text.ElideRight
                }
            }
        }
    }
    UqText {
        visible: root.all.length > root.most
        text: "and " + (root.all.length - root.most) + " more"
        color: Theme.textMuted
    }
    UqText {
        Layout.fillWidth: true
        visible: text !== ""
        text: C.note(Bridge.calendar)
        color: Theme.textMuted
        wrapMode: Text.Wrap
    }
    UqChip {
        objectName: "editCalendars"
        Layout.fillWidth: true
        rest: "transparent"
        label: root.calendars > 0 ? "Change the calendars…" : "Show events from a calendar…"
        onActivated: root.editCalendars()
    }
}
