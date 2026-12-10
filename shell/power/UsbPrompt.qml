pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../services"
import "../osk"

// "Allow this USB device?" for a device USBGuard switched off (services/UsbGuard.qml). Top
// centre of the focused monitor, one device at a time. It takes the keyboard only when clicked,
// so a device that types can't answer for you. Hidden while the screen is locked: devices stay
// off until someone who unlocked says otherwise.
PanelWindow {
    id: root

    readonly property var device: UsbGuard.current
    readonly property bool shown: device !== null && !Bridge.locked
    readonly property int more: Math.max(0, UsbGuard.pending.length - 1)

    visible: shown || card.visible
    screen: {
        var m = Hyprland.focusedMonitor, list = Quickshell.screens;
        if (m)
            for (var i = 0; i < list.length; i++)
                if (list[i].name === m.name)
                    return list[i];
        return list.length > 0 ? list[0] : null;
    }
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-usb-prompt"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand
    exclusionMode: ExclusionMode.Ignore
    anchors.top: true
    margins.top: Theme.gapOut * 4
    implicitWidth: 400
    implicitHeight: layout.implicitHeight + Theme.gapOut * 2

    function answer(how) {
        if (root.device)
            UsbGuard.answer(root.device.id, how);
    }

    component Choice: UqPick {
        id: choice
        required property string label
        required property string how
        property bool main: false
        Layout.preferredWidth: choiceText.implicitWidth + Theme.gapOut * 2
        Layout.preferredHeight: 32
        hovered: choiceMouse.containsMouse
        rest: main ? Theme.accent : Theme.surfaceAlt
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: root.answer(how)
        Keys.onReturnPressed: root.answer(how)
        Keys.onSpacePressed: root.answer(how)
        Keys.onEscapePressed: root.answer("keep")

        UqText {
            id: choiceText
            anchors.centerIn: parent
            text: choice.label
            color: choice.main ? Theme.accentText : choice.ink
        }
        MouseArea {
            id: choiceMouse
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.answer(choice.how)
        }
    }

    UqCard {
        id: card
        objectName: "usbPrompt"
        anchors.fill: parent
        shown: root.shown
        origin: Item.Top
        Accessible.role: Accessible.Dialog
        Accessible.name: "Allow this USB device?"

        ColumnLayout {
            id: layout
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn * 2

            UqText {
                Layout.fillWidth: true
                text: root.more > 0 ? "Allow this USB device? (" + root.more + " more waiting)" : "Allow this USB device?"
                font.bold: true
                font.pixelSize: Theme.fontSize + 2
            }
            UqText {
                Layout.fillWidth: true
                text: root.device ? root.device.name : ""
            }
            UqText {
                Layout.fillWidth: true
                text: root.device ? "It says it is " + root.device.what + ". It stays switched off until you allow it." : ""
                color: Theme.textMuted
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
            UqText {
                Layout.fillWidth: true
                visible: root.device !== null && root.device.warn
                text: "It also says it is a keyboard, which is how a bad USB stick types commands. Only allow it if you know what it is."
                color: Theme.warning
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                spacing: Theme.gapIn * 2

                Choice { objectName: "usbKeep"; label: "Keep it off"; how: "keep" }
                Choice { objectName: "usbOnce"; label: "Allow this time"; how: "once" }
                Choice { objectName: "usbAlways"; label: "Always allow"; how: "always"; main: !(root.device && root.device.warn) }
            }
        }
    }

    // A controller's d-pad steps over what is in here.
    PanelWalker {
        window: root
        active: root.visible
    }
}
