import QtQuick
import "../core"

// A small button on the capture cards (ShotPreview, FoundCard): the primary one is filled with
// the accent, the others are outlined; `rest` fills one that sits on a picture.
Rectangle {
    id: b
    property string label: ""
    property bool primary: false
    property color rest: "transparent"
    signal activated()

    implicitHeight: 28
    implicitWidth: bText.implicitWidth + Theme.gapIn * 5
    radius: Theme.radiusControl
    color: primary ? (bMouse.containsMouse ? Qt.lighter(Theme.accent, 1.12) : Theme.accent)
                   : (bMouse.containsMouse ? Theme.surfaceAlt : b.rest)
    Behavior on color { ColorAnimation { duration: Motion.fast } }
    border.color: primary ? Theme.accent : (activeFocus ? Theme.accent : Theme.border)
    border.width: primary ? 0 : 1
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: b.label
    Accessible.onPressAction: b.activated()
    Keys.onSpacePressed: b.activated()
    Keys.onReturnPressed: b.activated()

    UqText {
        id: bText
        anchors.centerIn: parent
        text: b.label
        baseBold: b.primary
        color: b.primary ? Theme.accentText : Theme.text
    }
    MouseArea {
        id: bMouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: b.activated()
    }
}
