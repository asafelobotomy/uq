pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import "../core"
import "../logic/closebtn.js" as CloseBtn

// One screen's close buttons and Esc hint (WindowButtons.qml). A transparent surface on the Top
// layer that takes input only over the buttons, so the windows under it work as before.
PanelWindow {
    id: layer

    // Passed in from WindowButtons.qml.
    property var root
    property var own: ({})

    readonly property var monitor: Hyprland.monitorFor(screen)
    readonly property var ipc: monitor ? monitor.lastIpcObject : null
    // The workspace shown here: an open special workspace (the scratchpad) is above the rest.
    property var shownWs: {
        var o = layer.ipc;
        if (o && o.specialWorkspace && o.specialWorkspace.id)
            return [o.specialWorkspace.id];
        return monitor && monitor.activeWorkspace ? [monitor.activeWorkspace.id] : [];
    }
    readonly property var origin: ({ x: layer.monitor ? layer.monitor.x : 0, y: layer.monitor ? layer.monitor.y : 0 })
    readonly property var buttons: root.buttonsOn
        ? CloseBtn.buttons(root.windows, shownWs, origin, own) : []
    readonly property var hintWin: {
        var w = root.hinted !== "" ? root.windowAt(root.hinted) : null;
        return w && shownWs.indexOf(w.ws) >= 0 ? w : null;
    }

    color: "transparent"
    visible: buttons.length > 0 || hintWin !== null
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "uq-winbuttons"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    // Input only over the buttons.
    mask: Region { id: maskRegion }
    Instantiator {
        id: regions
        model: layer.buttons.length
        delegate: Region {
            required property int index
            readonly property var b: layer.buttons[index] || null
            x: b ? b.x : 0
            y: b ? b.y : 0
            width: b ? b.size : 0
            height: b ? b.size : 0
        }
        onObjectAdded: layer.syncMask()
        onObjectRemoved: layer.syncMask()
    }
    function syncMask() {
        var list = [];
        for (var i = 0; i < regions.count; i++)
            if (regions.objectAt(i))
                list.push(regions.objectAt(i));
        maskRegion.regions = list;
    }

    Repeater {
        model: layer.buttons
        delegate: Item {
            id: btn
            required property var modelData
            objectName: "winClose"
            x: modelData.x
            y: modelData.y
            width: modelData.size
            height: modelData.size
            opacity: hit.containsMouse ? 1 : 0.85
            Accessible.role: Accessible.Button
            Accessible.name: "Close the window"
            Accessible.onPressAction: layer.root.close(btn.modelData.address)
            readonly property color ink: hit.containsMouse ? Theme.bg : Theme.text
            Rectangle {
                anchors.fill: parent
                radius: width / 2
                color: hit.containsMouse ? Theme.error : Theme.surface
                border.color: Theme.border
                border.width: Theme.borderWidth
                Behavior on color { ColorAnimation { duration: Motion.fast } }
            }
            // Two crossed strokes, drawn (not a font glyph) like the bar tabs' close button.
            Repeater {
                model: [45, -45]
                delegate: Rectangle {
                    required property real modelData
                    anchors.centerIn: parent
                    width: btn.width * 0.44
                    height: Math.max(2, Math.round(btn.width / 12))
                    radius: height / 2
                    rotation: modelData
                    color: btn.ink
                }
            }
            MouseArea {
                id: hit
                anchors.fill: parent
                hoverEnabled: true
                onClicked: layer.root.close(btn.modelData.address)
            }
        }
    }

    // "Esc again to close": the app left its popup open after the first Esc.
    Rectangle {
        id: hint
        objectName: "escHint"
        readonly property var at: CloseBtn.hintAt(layer.hintWin, layer.origin, width, height)
        visible: at !== null
        x: at ? at.x : 0
        y: at ? at.y : 0
        width: hintText.implicitWidth + Theme.gapOut * 3
        height: hintText.implicitHeight + Theme.gapOut * 1.5
        radius: Theme.radius
        color: Theme.surface
        border.color: Theme.accent
        border.width: Math.max(2, Theme.borderWidth)
        UqText {
            id: hintText
            anchors.centerIn: parent
            text: "Press Esc again to close"
            font.pixelSize: Theme.fontSize * 1.15
        }
    }
}
