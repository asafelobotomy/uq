pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"

// Says so when the controller stops or starts driving the desktop (a game took focus, or the
// pause chord), for a moment, at the bottom of the focused monitor. Takes no input at all.
PanelWindow {
    id: root

    property bool shown: false
    property string message: ""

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
    WlrLayershell.namespace: "uq-pad-toast"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    anchors.bottom: true
    margins.bottom: Math.round((screen ? screen.height : 1080) * 0.1)
    implicitWidth: label.implicitWidth + Theme.gapOut * 4
    implicitHeight: 44

    function say() {
        if (!PadLink.paused)
            root.message = "Controller on";
        else if (PadLink.why === "game")
            root.message = "Controller left to the game";
        else if (PadLink.why === "off")
            root.message = "Controller control is off";
        else
            root.message = "Controller paused";
        root.shown = true;
        hide.restart();
    }

    Connections {
        target: PadLink
        function onPauseChanged() { root.say(); }
    }
    Timer {
        id: hide
        interval: 1800
        onTriggered: root.shown = false
    }

    UqCard {
        id: card
        objectName: "padToast"
        anchors.fill: parent
        shown: root.shown
        origin: Item.Bottom
        UqText {
            id: label
            anchors.centerIn: parent
            text: root.message
        }
    }
}
