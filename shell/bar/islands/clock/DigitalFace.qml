import QtQuick
import "../../../core"
import "../../../logic/clockface.js" as Face

// The time in figures: "14:30", "14:30:45" or "2:30 PM". With `blink`, the colons fade out on
// odd seconds and back in on even ones; under reduced motion they stay lit.
Row {
    id: face

    property date date: new Date()
    property bool h24: true
    property bool seconds: false
    property bool blink: false
    readonly property var parts: Face.parts(date, h24, seconds)
    readonly property bool colonLit: !blink || Settings.reduceMotion || Face.colonOn(date)
    readonly property string family: seconds ? Theme.fontMono : Theme.fontUi

    component Figures: UqText {
        baseFamily: face.family
        elide: Text.ElideNone
    }
    component Colon: Figures {
        text: ":"
        opacity: face.colonLit ? 1 : 0.15
        Behavior on opacity { NumberAnimation { duration: Motion.base; easing.type: Motion.easing } }
    }

    Figures { text: face.parts.hour }
    Colon { objectName: "clockColon" }
    Figures { text: face.parts.minute }
    Colon { visible: face.seconds }
    Figures {
        visible: face.seconds
        text: face.parts.second
    }
    Figures {
        visible: face.parts.suffix !== ""
        text: " " + face.parts.suffix
    }
}
