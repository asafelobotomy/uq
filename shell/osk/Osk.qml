pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../logic/osk.js" as K

// The floating on-screen keyboard. It never takes the keyboard focus (the window being typed
// into keeps it) and only the card takes clicks: the rest of its window lets them through. Drag
// the grip to move it anywhere; it stays where it was put until the session ends. What a key
// does is in OskState; uqpad does the typing.
PanelWindow {
    id: root

    // The monitor it opened on; it doesn't follow focus while open.
    property var openedOn: null
    readonly property real sw: screen ? screen.width : 1280
    readonly property real sh: screen ? screen.height : 720
    // A key is about a twenty-second of the screen's width, within sensible sizes, and a
    // multiple of four so that the quarter-width keys of the bottom row land on whole pixels.
    // It grows with the theme's text size too (11 is the size uQ ships with).
    readonly property real textScale: Math.max(0.9, Math.min(1.3, Theme.fontSize / 11))
    readonly property real unit: Math.round(Math.max(40, Math.min(68, sw / 22)) * textScale / 4) * 4

    visible: OskState.open || card.visible
    screen: openedOn ? openedOn : screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-osk"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }
    mask: Region { item: card }

    function screenFor(monitor) {
        var list = Quickshell.screens;
        if (monitor)
            for (var i = 0; i < list.length; i++)
                if (list[i].name === monitor.name)
                    return list[i];
        return list.length > 0 ? list[0] : null;
    }

    Connections {
        target: OskState
        function onOpenChanged() {
            if (OskState.open)
                root.openedOn = root.screenFor(Hyprland.focusedMonitor);
        }
    }
    Connections {
        target: Bridge
        function onLockedChanged() {
            OskState.locked = Bridge.locked;
            if (Bridge.locked)
                OskState.hide();
        }
    }

    readonly property var at: K.clampPos(
        OskState.posX < 0 ? (sw - card.width) / 2 : OskState.posX,
        OskState.posY < 0 ? sh - card.height - Math.round(sh * 0.06) : OskState.posY,
        card.width, card.height, sw, sh, Theme.gapOut)

    UqCard {
        id: card
        objectName: "oskCard"
        shown: OskState.open
        origin: Item.Bottom
        x: root.at.x
        y: root.at.y
        width: K.UNITS * root.unit + Theme.gapOut * 2 - Theme.gapIn
        height: grip.height + keys.height + Theme.gapOut

        // The grip: drag to move the keyboard, with the close button at its end.
        Item {
            id: grip
            width: parent.width
            height: Math.round(root.unit * 0.5)
            Rectangle {
                anchors.centerIn: parent
                width: root.unit * 1.2
                height: 4
                radius: Math.min(2, Theme.radius)
                color: drag.containsMouse || drag.pressed ? Theme.accent : Theme.border
            }
            MouseArea {
                id: drag
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                property real grabX: 0
                property real grabY: 0
                onPressed: mouse => {
                    grabX = mouse.x;
                    grabY = mouse.y;
                }
                onPositionChanged: mouse => {
                    if (!pressed)
                        return;
                    var p = K.clampPos(card.x + mouse.x - grabX, card.y + mouse.y - grabY,
                                       card.width, card.height, root.sw, root.sh, Theme.gapOut);
                    OskState.posX = p.x;
                    OskState.posY = p.y;
                }
            }
            Rectangle {
                id: close
                objectName: "oskClose"
                anchors.right: parent.right
                anchors.rightMargin: Theme.gapOut - Theme.gapIn
                anchors.verticalCenter: parent.verticalCenter
                width: height
                height: parent.height - 6
                radius: Theme.radiusControl
                color: closeArea.containsMouse ? Theme.overlay : "transparent"
                Accessible.role: Accessible.Button
                Accessible.name: "Close the keyboard"
                Accessible.onPressAction: OskState.hide()
                UqText {
                    anchors.centerIn: parent
                    text: "✕"
                    color: Theme.textMuted
                    baseSize: Math.round(root.unit * 0.24)
                }
                MouseArea {
                    id: closeArea
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: OskState.hide()
                }
            }
        }

        Column {
            id: keys
            anchors.top: grip.bottom
            x: Theme.gapOut
            spacing: Theme.gapIn
            Repeater {
                model: OskState.layout
                delegate: Row {
                    id: line
                    required property var modelData
                    required property int index
                    spacing: Theme.gapIn
                    Repeater {
                        model: line.modelData
                        delegate: OskKey {
                            required property var modelData
                            required property int index
                            spec: modelData
                            unit: root.unit
                            held: OskState.held === modelData.id
                            on: (modelData.kind === "shift" && OskState.shiftNow > 0)
                                || (modelData.kind === "mod" && OskState.mods.indexOf(modelData.key) >= 0)
                            locked: modelData.kind === "shift" && OskState.shift === 2
                            current: OskState.cursorShown && OskState.cursor.row === line.index
                                && OskState.cursor.col === index
                            onPressed: {
                                OskState.cursorShown = false;
                                OskState.press(modelData);
                            }
                            onReleased: OskState.release()
                        }
                    }
                }
            }
        }
    }
}
