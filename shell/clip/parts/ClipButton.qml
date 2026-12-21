import QtQuick
import "../../core"

// A small framed push button in the clipboard history: Pause in the title row, Copy, Pin and
// Forget on the highlighted entry.
Rectangle {
    id: button

    required property string text
    // The full wording for a screen reader ("Pin this entry").
    property string name: text
    property color ink: Theme.text
    property color frame: Theme.border
    signal activated()

    implicitWidth: label.implicitWidth + Theme.gapIn * 3
    implicitHeight: label.implicitHeight + Theme.gapIn + 2
    radius: Theme.radiusInner
    color: mouse.containsMouse ? Theme.seeThrough(button.ink, 0.18) : "transparent"
    border.color: mouse.containsMouse ? button.ink : button.frame
    border.width: 1
    Behavior on color { ColorAnimation { duration: Motion.fast } }
    Accessible.role: Accessible.Button
    Accessible.name: button.name
    Accessible.onPressAction: button.activated()

    UqText {
        id: label
        anchors.centerIn: parent
        text: button.text
        color: button.ink
        Accessible.ignored: true
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: button.activated()
    }
}
