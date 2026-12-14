import QtQuick
import Quickshell
import Quickshell.Widgets
import "../core"

// One item on uqRadial's ring: a round tile with its icon, marked the way every uQ menu marks its
// choice (UqPick). The pointer over it aims at it, a click runs it.
UqPick {
    id: slot

    // { id, kind, arg, label, icon } with label and icon filled in for apps (Radial.qml).
    required property var item
    signal hoveredIn()
    signal activated()

    readonly property int iconSize: Math.round(width * 0.5)
    radius: width / 2
    rest: Theme.surfaceAlt
    hovered: mouse.containsMouse
    focused: selected
    Accessible.role: Accessible.Button
    Accessible.name: slot.item.label

    IconImage {
        anchors.centerIn: parent
        implicitSize: slot.iconSize
        source: Quickshell.iconPath(slot.item.icon || "application-x-executable", true)
            || Quickshell.iconPath("application-x-executable", true)
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onContainsMouseChanged: if (containsMouse) slot.hoveredIn()
        onClicked: slot.activated()
    }
}
