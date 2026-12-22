import QtQuick

// A small button with a word or a sign on it, drawn like every other choice (UqPick): a click,
// Enter or Space activates it. `said` is what a screen reader says when the label is a sign.
UqPick {
    id: chip

    property string label: ""
    property string said: label
    property bool bold: false
    signal activated()

    implicitWidth: Math.max(implicitHeight, chipText.implicitWidth + Theme.gapIn * 4)
    implicitHeight: chipText.implicitHeight + Theme.gapIn * 2
    hovered: chipMouse.containsMouse
    rest: Theme.surfaceAlt
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: chip.said
    Accessible.onPressAction: chip.activated()
    Keys.onSpacePressed: chip.activated()
    Keys.onReturnPressed: chip.activated()
    Keys.onEnterPressed: chip.activated()

    UqText {
        id: chipText
        anchors.centerIn: parent
        text: chip.label
        color: chip.ink
        baseBold: chip.bold
    }
    MouseArea {
        id: chipMouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: chip.activated()
    }
}
