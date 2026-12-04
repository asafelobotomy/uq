pragma ComponentBehavior: Bound
import QtQuick
import "../../../core"
import "../../../logic/clockface.js" as Face

// A binary clock: one column of dots for each figure of the time, the dots standing for 8, 4,
// 2 and 1 from the top, lit in the accent colour when they count. A column has only the dots
// its figure can need (two for the tens of the hours). Pairs of columns sit a little apart.
Row {
    id: face

    property var groups: []
    property bool h24: true
    property real side: 26
    readonly property var columns: Face.columns(groups, h24)
    readonly property int gap: 2
    readonly property int dot: Math.max(2, Math.floor((side - gap * 3) / 4))

    spacing: gap
    height: dot * 4 + gap * 3

    Repeater {
        model: face.columns.length
        delegate: Item {
            id: column
            required property int index
            readonly property var entry: face.columns[index]
            // More room before a column that starts a new pair.
            readonly property int lead: index > 0 && index % 2 === 0 ? face.gap * 2 : 0
            width: face.dot + lead
            height: face.height
            Column {
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                spacing: face.gap
                Repeater {
                    model: column.entry ? column.entry.bits.length : 0
                    delegate: Rectangle {
                        required property int index
                        readonly property bool lit: column.entry.bits[index] === true
                        width: face.dot
                        height: face.dot
                        radius: face.dot / 2
                        color: lit ? Theme.accent : Theme.overlay
                        Behavior on color { ColorAnimation { duration: Motion.fast } }
                    }
                }
            }
        }
    }
}
