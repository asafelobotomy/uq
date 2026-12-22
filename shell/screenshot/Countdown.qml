import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland
import "../core"

// A screenshot in a few seconds, so a menu can be opened first: counts down in the middle of the
// bottom edge, goes away, then the screen under the pointer is taken. `uq-screenshot after N`
// calls it. It never takes the keyboard (that would close the menu); a click on it calls it off.
PanelWindow {
    id: root

    property int left: 0

    visible: left > 0 && !Bridge.locked
    screen: Quickshell.screens.find(function (s) { return Hyprland.focusedMonitor && s.name === Hyprland.focusedMonitor.name; }) || null
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-countdown"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.bottom: true
    margins.bottom: Theme.gapOut * 6
    implicitWidth: card.width
    implicitHeight: card.height

    function start(seconds) {
        if (Bridge.locked || !(seconds >= 1 && seconds <= 60))
            return false;
        root.left = seconds;
        tick.restart();
        return true;
    }

    IpcHandler {
        target: "countdown"

        function start(seconds: int): string {
            return root.start(seconds) ? "ok" : "ignored";
        }
        function cancel(): string {
            root.left = 0;
            return "ok";
        }
    }
    Timer {
        id: tick
        interval: 1000
        repeat: true
        running: root.left > 0
        onTriggered: {
            root.left -= 1;
            if (root.left === 0 && !Bridge.locked)
                gone.restart();
        }
    }
    // A few frames for the card to leave the screen.
    Timer {
        id: gone
        interval: 200
        onTriggered: Quickshell.execDetached(["uq-screenshot", "screen"])
    }

    Rectangle {
        id: card
        width: words.implicitWidth + Theme.gapOut * 4
        height: words.implicitHeight + Theme.gapOut * 2
        radius: Theme.radius
        color: Theme.surface
        border.color: Theme.accent
        border.width: Theme.borderWidth
        Accessible.role: Accessible.StaticText
        Accessible.name: words.text
        UqText {
            id: words
            anchors.centerIn: parent
            text: "Screenshot in " + root.left + " · click to cancel"
            baseBold: true
        }
        // uq-nav: `uq-screenshot after` again or its IPC cancel does the same; taking keys here
        // would close the menu being photographed.
        MouseArea {
            anchors.fill: parent
            onClicked: root.left = 0
        }
    }
}
