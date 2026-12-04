pragma ComponentBehavior: Bound
import QtQuick
import "../../../core"

// A flip clock: each figure on its own card, the pairs (hours, minutes, seconds) set a little
// apart, and "AM"/"PM" after them on the 12-hour clock.
Row {
    id: face

    // ["14", "30"] or ["2", "30", "45"] (clockface.js groups).
    property var groups: []
    property string suffix: ""
    // No room to spare (the island at Small): hours and minutes only.
    property bool compact: false
    readonly property int shown: compact ? Math.min(2, groups.length) : groups.length

    spacing: Theme.gapIn

    Repeater {
        model: face.shown
        delegate: Row {
            id: pair
            required property int index
            readonly property string figures: face.groups[index] || ""
            spacing: 2
            Repeater {
                model: pair.figures.length
                delegate: FlipDigit {
                    required property int index
                    value: pair.figures.charAt(index)
                }
            }
        }
    }
    UqText {
        visible: face.suffix !== "" && !face.compact
        anchors.verticalCenter: parent.verticalCenter
        text: face.suffix
        color: Theme.textMuted
        elide: Text.ElideNone
    }
}
