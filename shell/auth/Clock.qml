import QtQuick
import "../core"

// The large time and the date, as the lock screen and the greeter show them. `date` comes from the
// caller (a SystemClock under Quickshell, anything under qmltestrunner).
Column {
    id: clock

    property date date: new Date()
    property real sizeFactor: 1
    // False shows 12 hours with AM and PM, as the desktop's clock does when set that way.
    property bool h24: true

    spacing: Theme.gapOut

    UqText {
        anchors.horizontalCenter: parent.horizontalCenter
        objectName: "clockTime"
        text: Qt.formatDateTime(clock.date, clock.h24 ? "HH:mm" : "h:mm AP")
        font.pixelSize: Theme.fontSize * 6 * clock.sizeFactor
        Accessible.role: Accessible.StaticText
        Accessible.name: "Time " + text
    }
    UqText {
        anchors.horizontalCenter: parent.horizontalCenter
        text: Qt.formatDateTime(clock.date, "dddd d MMMM")
        font.pixelSize: Theme.fontSize * 1.5 * clock.sizeFactor
        color: Theme.textMuted
        Accessible.role: Accessible.StaticText
        Accessible.name: "Date " + text
    }
}
