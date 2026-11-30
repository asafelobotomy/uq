import QtQuick
import "../core"

// One key of the on-screen keyboard. It only reports: `pressed` when the pointer or a finger
// goes down on it, `released` when it comes up (or leaves).
Rectangle {
    id: key

    // The key from logic/osk.js: { id, label, w, kind, key }.
    required property var spec
    // Lit: a held modifier, Shift, or the layer key.
    property bool on: false
    // Locked on (caps lock).
    property bool locked: false
    // The controller's highlight is on this key.
    property bool current: false
    // Down now.
    property bool held: false
    property real unit: 48
    signal pressed()
    signal released()

    readonly property bool wide: spec.label.length > 1
    width: Math.round(spec.w * unit) - Theme.gapIn
    height: unit - Theme.gapIn
    radius: Theme.radiusControl
    color: held ? Theme.accent : (on ? Theme.overlay : (area.containsMouse ? Theme.overlay : Theme.surfaceAlt))
    border.width: current || locked ? Math.max(2, Theme.borderWidth) : 0
    border.color: Theme.accent
    Behavior on color { ColorAnimation { duration: Motion.fast } }

    Accessible.role: Accessible.Button
    Accessible.name: spec.kind === "char" && spec.key === " " ? "Space" : (spec.id === "bksp" ? "Backspace"
        : (spec.id === "enter" ? "Enter" : (spec.id === "shift" ? "Shift" : spec.label)))
    Accessible.onPressAction: {
        key.pressed();
        key.released();
    }

    UqText {
        anchors.centerIn: parent
        text: key.spec.label
        color: key.held ? Theme.accentText : Theme.text
        baseSize: Math.round(key.unit * (key.wide ? 0.26 : 0.36))
        baseFamily: Theme.fontUi
    }
    // The space bar's mark.
    Rectangle {
        visible: key.spec.kind === "char" && key.spec.key === " "
        anchors.centerIn: parent
        width: parent.width * 0.4
        height: 3
        radius: Math.min(2, Theme.radius)
        color: key.held ? Theme.accentText : Theme.textMuted
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        onPressed: key.pressed()
        onReleased: key.released()
        onCanceled: key.released()
    }
}
