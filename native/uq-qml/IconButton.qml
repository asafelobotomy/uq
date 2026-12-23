// uq-qml 1.2.0
// A round, flat button with one of the app's icons, tinted to `tint`, and a tooltip. Icons are
// `<iconDir><iconName>.svg`; iconDir defaults to the module's icons/ folder beside qml/.
// Tab reaches it (a click leaves the keyboard where it was); Space or Enter presses it, also in
// a window with a shortcut of its own on that key.
import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl as Impl

AbstractButton {
    id: btn
    property string iconName
    property string iconDir: Qt.resolvedUrl("../icons/")
    property string tip
    property color tint: Theme.text
    // Shows where the keyboard is; give it the ink's colour on an accent-coloured row.
    property color ring: Theme.accent
    property real size: 40
    property bool active: false

    implicitWidth: size
    implicitHeight: size
    focusPolicy: Qt.TabFocus
    hoverEnabled: true
    Accessible.name: tip
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()
    Keys.onShortcutOverride: ev => ev.accepted = ev.modifiers === Qt.NoModifier
        && (ev.key === Qt.Key_Space || ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter)
    display: AbstractButton.IconOnly
    icon.source: iconName ? iconDir + iconName + ".svg" : ""
    icon.width: Math.round(size * 0.55)
    icon.height: Math.round(size * 0.55)
    icon.color: btn.active ? Theme.accent : btn.tint

    background: Item {
        Rectangle {
            anchors.fill: parent
            radius: width / 2
            color: btn.tint
            opacity: btn.down ? 0.24 : btn.hovered ? 0.14 : 0
            Behavior on opacity { NumberAnimation { duration: Theme.motionBase; easing.type: Theme.easing } }
        }
        Rectangle {
            objectName: "focusRing"
            anchors.fill: parent
            visible: btn.visualFocus
            radius: width / 2
            color: "transparent"
            border.color: btn.ring
            border.width: 2
        }
    }
    contentItem: Impl.IconImage {
        source: btn.icon.source
        sourceSize: Qt.size(btn.icon.width, btn.icon.height)
        color: btn.icon.color
        opacity: btn.enabled ? 1 : 0.4
        fillMode: Image.Pad
    }

    ToolTip.visible: (hovered || visualFocus) && tip.length > 0
    ToolTip.delay: 600
    ToolTip.text: tip
}
