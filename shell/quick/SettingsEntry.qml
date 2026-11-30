import QtQuick
import QtQuick.Layouts
import Quickshell
import "../core"
import "../logic/quickui.js" as U

// The button at the bottom of quick settings: "Sound settings…" under the Sound tab, and so on
// (quickui.js tabSettings). It runs `uqctl settings [page]` (which raises uq-settings, or starts
// it) with a fixed argv (quickui.js settingsArgv), then closes the panel. A group's own link
// (a Wi-Fi network that needs its password, pairing a Bluetooth device) goes through openPage().
Rectangle {
    id: root

    // The Settings page this opens ("" for the page Settings last showed) and what it says.
    property string page: ""
    property string label: "Settings…"

    function openPage(id) {
        Quickshell.execDetached(U.settingsArgv(id));
        Surfaces.close();
    }
    function open() {
        openPage(root.page);
    }

    Layout.fillWidth: true
    implicitHeight: 32
    radius: Theme.radiusControl
    color: mouse.containsMouse ? Theme.overlay : Theme.surfaceAlt
    Behavior on color { ColorAnimation { duration: Motion.fast } }
    activeFocusOnTab: true
    border.color: Theme.accent
    border.width: activeFocus ? 1 : 0
    Accessible.role: Accessible.Button
    Accessible.name: root.label
    Accessible.onPressAction: root.open()
    Keys.onSpacePressed: root.open()
    Keys.onReturnPressed: root.open()

    UqText {
        anchors.fill: parent
        anchors.leftMargin: Theme.gapIn * 2
        anchors.rightMargin: Theme.gapIn * 2
        verticalAlignment: Text.AlignVCenter
        text: root.label
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: root.open()
    }
}
