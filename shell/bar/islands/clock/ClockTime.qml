pragma ComponentBehavior: Bound
import QtQuick
import "../../../core"
import "../../../logic/clockface.js" as Face

// The time on the clock island, drawn in the chosen style (shell.bar.options.clock.style):
// digital, digital with a blinking colon, flip cards, a clock face, words or binary dots.
// `room` is the height there is to draw in (the face and the dots fill it).
Item {
    id: time

    property string style: "digital"
    property date date: new Date()
    property bool h24: true
    property bool seconds: false
    property real room: 26
    // The island is Small: a flip clock leaves out the seconds and AM/PM.
    property bool compact: false

    implicitWidth: loader.item ? loader.item.implicitWidth : 0
    implicitHeight: loader.item ? loader.item.implicitHeight : 0

    Loader {
        id: loader
        anchors.centerIn: parent
        sourceComponent: time.style === "flip" ? flip
            : time.style === "analog" ? analog
            : time.style === "binary" ? binary
            : time.style === "words" ? words : digital
    }

    Component {
        id: digital
        DigitalFace {
            date: time.date
            h24: time.h24
            seconds: time.seconds
            blink: time.style === "blink"
        }
    }
    Component {
        id: flip
        FlipFace {
            groups: Face.groups(time.date, time.h24, time.seconds)
            suffix: Face.parts(time.date, time.h24, false).suffix
            compact: time.compact
        }
    }
    Component {
        id: analog
        AnalogFace {
            date: time.date
            seconds: time.seconds
            side: time.room
        }
    }
    Component {
        id: binary
        BinaryFace {
            groups: Face.groups(time.date, time.h24, time.seconds)
            h24: time.h24
            side: time.room
        }
    }
    Component {
        id: words
        UqText {
            objectName: "clockWords"
            text: Face.words(time.date)
            elide: Text.ElideNone
        }
    }
}
