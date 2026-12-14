import QtQuick
import "../core"

// The keyboard button on the lock and login cards: shows or hides the on-screen keyboard
// (AuthKeys) for people with only a pointer or a touch screen. Keyboard and controller users
// reach the keys with Down from the field, so it stays out of the Tab order.
UqPick {
    id: button

    property bool open: false
    signal activated()

    implicitWidth: 32
    implicitHeight: 32
    hovered: mouse.containsMouse
    selected: open
    Accessible.role: Accessible.Button
    Accessible.name: open ? "Hide the on-screen keyboard" : "Show the on-screen keyboard"
    Accessible.onPressAction: button.activated()

    UqText {
        anchors.centerIn: parent
        text: "⌨"
        color: button.ink
        baseSize: 16
    }
    // uq-nav: a pointer-only twin of Down from the field (the keys' own way in).
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: button.activated()
    }
}
