import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../logic/timers.js" as T

// A timer or an alarm that rings: a card at the top of the main screen, over full screen windows
// too, with its sound repeating until it is answered (for T.RING_MS at most; the card stays). It
// rings under Do not disturb, since it was asked for, and never takes the keyboard. While locked
// only the sound plays; the card is there after unlocking.
PanelWindow {
    id: root

    readonly property bool rings: Timers.ringing.length > 0
    property real since: 0

    onRingsChanged: {
        if (root.rings)
            root.since = Date.now();
    }

    visible: rings && !Bridge.locked
    screen: Outputs.primaryScreen(Quickshell.screens)
        || Quickshell.screens.find(function (s) { return Hyprland.focusedMonitor && s.name === Hyprland.focusedMonitor.name; }) || null
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-timers"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.top: true
    margins.top: WindowLook.gapTop + BarLayout.unit + Theme.gapOut
    implicitWidth: Math.max(1, body.implicitWidth)
    implicitHeight: Math.max(1, body.implicitHeight)

    Timer {
        interval: 3000
        repeat: true
        triggeredOnStart: true
        running: root.rings
        onTriggered: {
            if (Date.now() - root.since < T.RING_MS)
                Sounds.play("alarm-clock-elapsed", 0);
        }
    }

    RingBody {
        id: body
        anchors.fill: parent
        entries: Timers.ringing
        onChanged: function (id, what) { Timers.change(id, what); }
    }
}
