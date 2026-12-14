// uq-nav 1.0.0
// The keyboard's mark, in uQ's shell and its apps: an accent frame around whatever the keyboard
// (or a controller, which uQ turns into keys) is on. Vendor it unchanged next to your Theme.qml
// (a UqThemeBase) and register it in the same QML module.
//
//     Rectangle { id: card; activeFocusOnTab: true; UqFocusRing {} }
//     UqFocusRing { target: row; shown: row.activeFocus && !row.hovered }
//
// Put it inside the item it marks (or beside it, with `target`). It draws nothing else and
// takes no input, so it can sit over anything.
import QtQuick

Rectangle {
    id: ring

    // What it marks: the item it sits in, or a sibling.
    property Item target: parent
    // When it shows: while the target has the keyboard.
    property bool shown: !!target && target.activeFocus
    // How far outside the target it is drawn (negative: inside).
    property real inset: 2

    anchors.fill: target
    anchors.margins: -inset
    radius: Theme.radiusControl + Math.max(0, inset)
    color: "transparent"
    border.color: Theme.accent
    border.width: 2
    visible: shown
    z: 100
    antialiasing: true
}
