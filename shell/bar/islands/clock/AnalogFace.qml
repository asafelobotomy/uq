import QtQuick
import "../../../core"
import "../../../logic/clockface.js" as Face

// A small clock face `side` across: a ring, a mark at 12, 3, 6 and 9, an hour and a minute
// hand, and a second hand in the accent colour when seconds are shown. Hands move the short way
// round to their new place (Motion.base).
Item {
    id: face

    property date date: new Date()
    property bool seconds: false
    property real side: 26
    readonly property var hands: Face.hands(date, seconds)
    readonly property real r: side / 2

    implicitWidth: side
    implicitHeight: side

    Rectangle {
        anchors.fill: parent
        radius: face.r
        color: Theme.surfaceAlt
        border.color: Theme.textMuted
        border.width: 1
    }
    Repeater {
        model: 4
        delegate: Item {
            required property int index
            anchors.fill: parent
            rotation: index * 90
            Rectangle {
                x: face.r - 0.5
                y: 2.5
                width: 1
                height: 2
                color: Theme.textMuted
            }
        }
    }

    component Hand: Rectangle {
        id: hand
        property real angle: 0
        // The hand's length as a share of the face's radius.
        property real reach: 0.5
        x: face.r - width / 2
        y: face.r - height
        width: 2
        height: face.r * reach
        radius: width / 2
        color: Theme.text
        antialiasing: true
        transform: Rotation {
            origin.x: hand.width / 2
            origin.y: hand.height
            angle: hand.angle
            Behavior on angle {
                RotationAnimation { duration: Motion.base; direction: RotationAnimation.Shortest; easing.type: Motion.easing }
            }
        }
    }

    Hand {
        objectName: "handHour"
        angle: face.hands.hour
        reach: 0.5
    }
    Hand {
        objectName: "handMinute"
        angle: face.hands.minute
        reach: 0.78
    }
    Hand {
        objectName: "handSecond"
        visible: face.seconds
        angle: face.hands.second
        reach: 0.82
        width: 1
        color: Theme.accent
    }
    Rectangle {
        anchors.centerIn: parent
        width: 3
        height: 3
        radius: 1.5
        color: face.seconds ? Theme.accent : Theme.text
    }
}
