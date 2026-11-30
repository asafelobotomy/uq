pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../../core"
import ".."
import "../../osk"

// The built-in server's notification centre: a 400 px panel hung under the Notifications island
// when opened from it (on that island's screen), else at the top right of the focused monitor
// (SUPER+N), at most ~70% of the screen tall, with "Clear all", a Do Not Disturb toggle and
// Builtin.notifications (newest first). It is the "notifcentre" surface in Surfaces, opened by
// NotifBackend.toggleCentre() when the built-in backend is in use; it closes on a click outside
// (HyprlandFocusGrab), Esc, lock, or its monitor going. Opening it marks everything read.
PanelWindow {
    id: root

    readonly property bool shown: Surfaces.open === "notifcentre" && !Bridge.locked
    // The focused monitor at the moment the centre opened, so it stays put when the cursor (and
    // Hyprland's focus) crosses to another output. Followed live only while hidden.
    property var openedOn: null
    readonly property var target: Surfaces.screen ? Surfaces.screen
        : (openedOn ? openedOn : screenFor(Hyprland.focusedMonitor))
    readonly property int panelWidth: 400
    readonly property int maxHeight: Math.round((screen ? screen.height : 1080) * 0.7)
    // Where the bar puts its islands: Bar.qml's top margin plus its island height.
    readonly property int barBottom: WindowLook.gapTop + BarLayout.unit
    readonly property real dpr: screen ? screen.devicePixelRatio : 1

    property int placeX: Theme.gapOut
    property int placeY: barBottom + Theme.gapIn

    visible: shown
    screen: target
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "uq-notif-centre"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand
    exclusionMode: ExclusionMode.Ignore
    anchors.top: true
    anchors.left: true
    margins.top: placeY
    margins.left: placeX
    implicitWidth: panelWidth
    implicitHeight: Math.min(maxHeight, layout.implicitHeight + Theme.gapOut * 2)

    function screenFor(monitor) {
        if (!monitor)
            return null;
        var list = Quickshell.screens;
        for (var i = 0; i < list.length; i++)
            if (list[i].name === monitor.name)
                return list[i];
        return null;
    }

    // Right edge under the anchor (the Notifications island), kept on screen; with no anchor,
    // top-right of the screen. The anchor's scene position is in its bar window, which sits at
    // Bar.qml's margins. (QuickSettings.place does the same.)
    function place() {
        var a = Surfaces.anchor;
        var sw = screen ? screen.width : 1280;
        var x = sw - panelWidth - WindowLook.edgeRight, y = barBottom;
        if (a && typeof a.mapToItem === "function") {
            var p = a.mapToItem(null, a.width, a.height);
            x = WindowLook.edgeLeft + Math.round(p.x) + Theme.gapIn - panelWidth;
            y = WindowLook.gapTop + Math.round(p.y);
        }
        placeX = Math.max(0, Math.min(x, sw - panelWidth));
        placeY = y + Theme.gapIn;
    }

    function wipe() {
        flick.contentY = 0;
    }

    onShownChanged: {
        grabIncludesBar = false;
        if (shown)
            barJoinsGrab.restart();
        openedOn = shown ? screenFor(Hyprland.focusedMonitor) : null;
        wipe();
        if (shown) {
            place();
            Builtin.markRead();
            Qt.callLater(content.forceActiveFocus);
        }
    }
    onScreenChanged: if (shown) place()

    Connections {
        target: Quickshell
        // Close if our monitor was unplugged.
        function onScreensChanged() {
            if (!root.shown)
                return;
            var mine = Surfaces.screen ? Surfaces.screen : root.openedOn;
            if (!mine)
                return;
            var list = Quickshell.screens;
            for (var i = 0; i < list.length; i++)
                if (list[i] === mine)
                    return;
            Surfaces.close();
        }
    }
    // The centre belongs to the built-in backend; it closes if the backend changes under it.
    Connections {
        target: NotifBackend
        function onBackendChanged() {
            if (NotifBackend.backend !== "builtin" && Surfaces.open === "notifcentre")
                Surfaces.close();
        }
    }
    Connections {
        target: Surfaces
        function onWipe(surface) {
            if (surface === "notifcentre")
                root.wipe();
        }
    }

    HyprlandFocusGrab {
        // The bar window is included so a click on the Notifications island toggles the centre
        // closed instead of clearing the grab and reopening it. It joins a moment after the grab
        // starts, as in QuickSettings: Hyprland hands the keyboard to the first window on a new
        // grab's list, in no set order, and the bar takes no keyboard.
        windows: root.grabIncludesBar && Surfaces.anchor && Surfaces.anchor.barWindow
            ? [root, Surfaces.anchor.barWindow] : [root]
        active: root.visible
        onCleared: Surfaces.close()
    }
    property bool grabIncludesBar: false
    Timer {
        id: barJoinsGrab
        interval: 150
        onTriggered: root.grabIncludesBar = root.shown
    }

    UqCard {
        id: content
        anchors.fill: parent
        shown: root.shown
        // Darker than the notification cards it holds.
        color: Theme.bg
        focus: true
        Accessible.role: Accessible.Pane
        Accessible.name: "Notifications"
        Keys.onEscapePressed: Surfaces.close()

        ColumnLayout {
            id: layout
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn * 2

            // --- header ---
            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.gapIn * 2

                UqText {
                    Layout.fillWidth: true
                    text: "Notifications"
                    font.bold: true
                }

                // Do Not Disturb
                Rectangle {
                    id: dnd
                    readonly property bool on: NotifBackend.dnd
                    function toggle() {
                        NotifBackend.setDnd(!dnd.on);
                    }
                    implicitHeight: 24
                    implicitWidth: dndRow.implicitWidth + Theme.gapIn * 4
                    radius: Theme.radiusControl
                    color: dnd.on ? Theme.accent : (dndMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt)
                    Behavior on color { ColorAnimation { duration: Motion.fast } }
                    activeFocusOnTab: true
                    border.color: Theme.accent
                    border.width: activeFocus && !dnd.on ? 1 : 0
                    Accessible.role: Accessible.CheckBox
                    Accessible.checkable: true
                    Accessible.checked: dnd.on
                    Accessible.name: "Do Not Disturb"
                    Accessible.onPressAction: dnd.toggle()
                    Accessible.onToggleAction: dnd.toggle()
                    Keys.onSpacePressed: dnd.toggle()
                    Keys.onReturnPressed: dnd.toggle()

                    Row {
                        id: dndRow
                        anchors.centerIn: parent
                        spacing: Theme.gapIn
                        UqText {
                            text: "🔕"
                            color: dnd.on ? Theme.accentText : Theme.text
                        }
                        UqText {
                            text: "Do Not Disturb"
                            color: dnd.on ? Theme.accentText : Theme.text
                        }
                    }
                    MouseArea {
                        id: dndMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: dnd.toggle()
                    }
                }

                // Clear all
                Rectangle {
                    id: clear
                    implicitHeight: 24
                    implicitWidth: clearText.implicitWidth + Theme.gapIn * 4
                    radius: Theme.radiusControl
                    color: clearMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt
                    Behavior on color { ColorAnimation { duration: Motion.fast } }
                    activeFocusOnTab: true
                    enabled: Builtin.notifications.length > 0
                    opacity: enabled ? 1 : 0.5
                    border.color: Theme.accent
                    border.width: activeFocus ? 1 : 0
                    Accessible.role: Accessible.Button
                    Accessible.name: "Clear all notifications"
                    Accessible.onPressAction: Builtin.clearAll()
                    Keys.onSpacePressed: Builtin.clearAll()
                    Keys.onReturnPressed: Builtin.clearAll()

                    UqText {
                        id: clearText
                        anchors.centerIn: parent
                        text: "Clear all"
                    }
                    MouseArea {
                        id: clearMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: Builtin.clearAll()
                    }
                }
            }

            UqText {
                Layout.fillWidth: true
                visible: Builtin.notifications.length === 0
                horizontalAlignment: Text.AlignHCenter
                text: "No notifications"
                color: Theme.textMuted
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }

            // --- the list ---
            Flickable {
                id: flick
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredHeight: list.implicitHeight
                visible: Builtin.notifications.length > 0
                clip: true
                contentWidth: width
                contentHeight: list.implicitHeight
                boundsBehavior: Flickable.StopAtBounds

                Column {
                    id: list
                    width: flick.width
                    spacing: Theme.gapIn * 2

                    // Empty while hidden, so store changes don't rebuild cards nobody sees.
                    Repeater {
                        model: root.shown ? Builtin.notifications : []
                        delegate: NotifCard {
                            required property var modelData
                            notification: modelData
                            width: list.width
                            dpr: root.dpr
                        }
                    }
                }
            }
        }
    }

    // A controller's d-pad steps over what is in here.
    PanelWalker {
        window: root
        active: root.visible
    }
}
