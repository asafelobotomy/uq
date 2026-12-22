import QtQuick
import "../core"

// A shortcut's keys as key caps: ["Super", "Shift", "T"].
Row {
    id: root
    property var keys: []
    // Keys you chose yourself, in the accent colour.
    property bool own: false

    spacing: Math.round(Theme.gapIn / 2)

    Repeater {
        model: root.keys
        delegate: Rectangle {
            id: cap
            required property string modelData
            width: Math.max(height, name.implicitWidth + Theme.gapIn * 2)
            height: Math.round(Theme.fontSize * 1.8)
            radius: Math.min(Theme.radiusControl, height / 3)
            color: Theme.surfaceAlt
            border.width: 1
            border.color: root.own ? Theme.accent : Theme.border
            UqText {
                id: name
                anchors.centerIn: parent
                text: cap.modelData
                color: root.own ? Theme.accent : Theme.text
                font.pixelSize: Math.max(1, Theme.fontSize - 1)
            }
        }
    }
}
