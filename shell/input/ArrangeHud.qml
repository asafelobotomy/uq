pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../osk"

// While a window is being moved or resized with the arrow keys (the uq_arrange key mode, see
// crates/uq-core/src/lua/input.lua), a card at the bottom of the focused monitor says what the
// keys do. Its buttons press those same keys (through uqpad), so the mouse alone can arrange a
// window too. It never takes the keyboard: the keys belong to the key mode.
PanelWindow {
    id: root

    readonly property bool sizing: InputBus.arrangeMode === "size"

    visible: InputBus.arranging || card.visible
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
    WlrLayershell.namespace: "uq-arrange"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.bottom: true
    margins.bottom: Math.round((screen ? screen.height : 1080) * 0.06)
    implicitWidth: row.implicitWidth + Theme.gapOut * 2
    implicitHeight: row.implicitHeight + Theme.gapOut * 2
    mask: Region { item: card }

    function press(key) {
        if (key !== "")
            PadLink.send({ cmd: "key", key: key });
    }

    component KeyButton: UqPick {
        id: kb
        property string label: ""
        property string key: ""
        property bool on: false
        selected: on
        rest: Theme.surfaceAlt
        hovered: area.containsMouse
        implicitWidth: Math.max(implicitHeight, txt.implicitWidth + Theme.gapOut * 2)
        implicitHeight: Math.round(Theme.fontSize * 3)
        Accessible.role: Accessible.Button
        Accessible.name: label
        UqText {
            id: txt
            anchors.centerIn: parent
            text: kb.label
            color: kb.ink
        }
        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.press(kb.key)
        }
    }

    UqCard {
        id: card
        objectName: "arrangeCard"
        anchors.fill: parent
        shown: InputBus.arranging
        origin: Item.Bottom

        RowLayout {
            id: row
            anchors.centerIn: parent
            spacing: Theme.gapIn

            UqText {
                Layout.rightMargin: Theme.gapOut
                text: root.sizing ? "Resizing: arrows make it narrower, wider, shorter or taller"
                                  : "Moving: arrows move the window"
            }
            KeyButton { label: "Move"; key: root.sizing ? "Tab" : ""; on: !root.sizing }
            KeyButton { label: "Resize"; key: root.sizing ? "" : "Tab"; on: root.sizing }
            KeyButton { label: "←"; key: "Left" }
            KeyButton { label: "↑"; key: "Up" }
            KeyButton { label: "↓"; key: "Down" }
            KeyButton { label: "→"; key: "Right" }
            KeyButton { label: "Done"; key: "Return" }
        }
    }
}
