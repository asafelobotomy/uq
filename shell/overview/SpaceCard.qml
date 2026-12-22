import QtQuick
import "../core"

// One workspace in the overview, behind its windows' tiles: a frame with its name. A click on it
// goes there; it lights up while a window is dragged over it.
UqPick {
    id: card

    // As from overview.js cards().
    required property var space
    // The band at the top that holds the name.
    required property int head
    property bool screens: false
    property bool dropHere: false
    signal hoveredIn()
    signal activated()

    readonly property bool goes: space.kind !== "minimised"
    readonly property bool empty: space.wins.length === 0
    usable: goes || dropHere
    // Over a window, only the window lights up; an empty workspace is the choice itself.
    hovered: dropHere || (empty && mouse.containsMouse)
    selected: false
    rest: Theme.surface
    radius: Theme.radius
    border.color: dropHere || focused || space.focused ? Theme.accent : Theme.border
    border.width: focused ? Math.max(2, Theme.borderWidth) : Theme.borderWidth
    Accessible.role: Accessible.Button
    Accessible.name: space.label

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        enabled: card.goes
        onContainsMouseChanged: if (containsMouse && card.empty) card.hoveredIn()
        onClicked: card.activated()
    }
    UqText {
        x: Theme.gapOut
        width: parent.width - Theme.gapOut * 2
        height: card.head
        verticalAlignment: Text.AlignVCenter
        text: card.space.label + (card.screens && card.space.monitor !== "" ? "  ·  " + card.space.monitor : "")
        color: card.space.focused ? Theme.accent : Theme.text
    }
    UqText {
        visible: card.empty
        anchors.centerIn: parent
        text: card.space.kind === "new" ? "+" : "Empty"
        baseSize: card.space.kind === "new" ? Theme.fontSize * 3 : Theme.fontSize
        color: Theme.textMuted
    }
}
