import QtQuick
import "../../core"

// A key drawn as a key cap, with what it does beside it (`does` "" for the cap alone).
Row {
    id: hint

    required property string key
    property string does: ""
    property color ink: Theme.textMuted
    property color frame: Theme.border

    spacing: Theme.gapIn

    Rectangle {
        implicitWidth: Math.max(implicitHeight, cap.implicitWidth + Theme.gapIn * 2)
        implicitHeight: cap.implicitHeight + 4
        radius: Math.min(Theme.radiusInner, 4)
        color: "transparent"
        border.color: hint.frame
        border.width: 1
        UqText {
            id: cap
            anchors.centerIn: parent
            text: hint.key
            baseSize: Theme.fontSize - 1
            color: hint.ink
        }
    }
    UqText {
        visible: hint.does !== ""
        anchors.verticalCenter: parent.verticalCenter
        text: hint.does
        color: hint.ink
    }
}
