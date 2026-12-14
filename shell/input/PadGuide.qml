pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../osk"
import "../logic/padguide.js" as G

// What every controller button does, while Select is held on its own for a moment (uqpad's
// "guide" event): the desktop's buttons beside the ones Select changes, or the on-screen
// keyboard's while it is up. Centred on the focused monitor; takes no input at all.
PanelWindow {
    id: root

    property bool shown: false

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
    WlrLayershell.namespace: "uq-pad-guide"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    implicitWidth: cols.implicitWidth + Theme.gapOut * 3
    implicitHeight: cols.implicitHeight + Theme.gapOut * 3

    Connections {
        target: PadLink
        function onEvent(what, verb, dir) {
            if (what === "guide")
                root.shown = verb === "show";
        }
        function onConnectedChanged() {
            if (!PadLink.connected)
                root.shown = false;
        }
    }

    component Table: ColumnLayout {
        id: table
        property string title: ""
        property var rows: []
        spacing: Theme.gapIn
        UqText {
            text: table.title
            baseBold: true
        }
        GridLayout {
            columns: 2
            columnSpacing: Theme.gapOut
            rowSpacing: Math.round(Theme.gapIn / 2)
            Repeater {
                model: table.rows.length * 2
                delegate: UqText {
                    required property int index
                    readonly property var r: table.rows[Math.floor(index / 2)]
                    text: index % 2 === 0 ? r[0] : r[1]
                    color: index % 2 === 0 ? Theme.accent : Theme.text
                    baseBold: index % 2 === 0
                }
            }
        }
    }

    UqCard {
        id: card
        objectName: "padGuide"
        anchors.fill: parent
        shown: root.shown

        RowLayout {
            id: cols
            anchors.centerIn: parent
            spacing: Theme.gapOut * 3
            Table {
                Layout.alignment: Qt.AlignTop
                title: OskState.open ? "On-screen keyboard" : "Buttons"
                rows: OskState.open ? G.KEYBOARD : G.DESKTOP
            }
            Table {
                Layout.alignment: Qt.AlignTop
                title: "Hold Select and press"
                rows: G.SELECT
            }
        }
    }
}
