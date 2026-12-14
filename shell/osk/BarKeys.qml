import QtQuick
import Quickshell
import Quickshell.Wayland

// The keyboard while walking the bar by keyboard (SUPER+B): a tiny see-through surface that
// maps with the walk and takes the keyboard (Hyprland gives a layer's exclusive keyboard when it
// maps, not when a mapped one asks), handing every key to the bar's BarWalker. When it goes, the
// keyboard goes back to the window that had it.
PanelWindow {
    id: root

    required property var walker

    visible: walker.keys
    screen: walker.barScreen
    color: "transparent"
    implicitWidth: 1
    implicitHeight: 1
    anchors { top: true; left: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-bar-keys"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive

    Item {
        id: catcher
        anchors.fill: parent
        focus: true
        Keys.onPressed: function (ev) { root.walker.key(ev); }
        // Another surface took the keyboard (a click elsewhere): the walk ends.
        onActiveFocusChanged: {
            console.log("uq-input: bar keys focus " + activeFocus);
            if (!activeFocus && root.walker.keys)
                root.walker.leaveKeys();
        }
    }
    onVisibleChanged: if (visible) catcher.forceActiveFocus()
}
