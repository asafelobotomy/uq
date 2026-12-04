import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../core"
import "../logic/barlayout.js" as L
import "islands"

// Edit mode's panel, at the bottom of the screen editing started on: what can be done, how many
// islands don't fit this screen, Add an Island, All settings, Undo and Done. It is what says
// that edit mode is on, and how to leave it. It holds the keyboard while no island popup is
// open: Left/Right choose an island, Shift+Left/Right move it, + and - change its size, Enter
// opens its settings, S opens all the settings, Delete removes it, A adds one, Ctrl+Z takes the
// last change back, Esc finishes. (Reset the bar is in All settings, and in Settings.)
PanelWindow {
    id: panel

    // The Bar this panel belongs to.
    property var bar: null
    property bool active: false

    screen: bar ? bar.screen : null
    // Unmapped for a moment when the Bar editor closes: a layer surface asking for the keyboard is
    // only given it when it maps, not when it changes its mind.
    visible: active && !Bridge.locked && !remap
    property bool remap: false
    color: "transparent"
    // Above the Bar editor's dim, as the bar is: Done, Undo and the way back to the dialog stay
    // lit and within reach while it is open.
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-bar-edit"
    WlrLayershell.keyboardFocus: BarLayout.activePopup || BarLayout.editorOpen ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Ignore
    anchors.bottom: true
    margins.bottom: Theme.gapOut * 2
    implicitWidth: box.implicitWidth
    implicitHeight: box.implicitHeight

    readonly property var order: bar ? L.order(BarLayout.layout, bar.fitted) : []
    readonly property int hiddenCount: bar ? bar.fitted.hiddenCount : 0

    function selectedAt() {
        for (var i = 0; i < order.length; i++)
            if (order[i].key === BarLayout.selected)
                return i;
        return -1;
    }
    function select(dir) {
        if (order.length === 0)
            return;
        var i = selectedAt();
        i = i < 0 ? (dir > 0 ? 0 : order.length - 1) : Math.max(0, Math.min(order.length - 1, i + dir));
        BarLayout.selected = order[i].key;
    }
    function current() {
        var i = selectedAt();
        return i < 0 ? null : order[i];
    }
    function resize(dir) {
        var c = current();
        if (c === null)
            return;
        var it = BarLayout.layout[c.zone][c.index];
        if (it.id === L.SEPARATOR)
            return;
        var s = L.stepSize(L.sizeOf(it), dir, it.units);
        if (s !== null)
            BarLayout.setSize(c.zone, c.index, s.size, s.units);
    }
    function addIsland() {
        var c = current();
        bar.openAdd(addButton, c);
    }

    Rectangle {
        id: box
        anchors.fill: parent
        implicitWidth: col.implicitWidth + Theme.gapOut * 2
        implicitHeight: col.implicitHeight + Theme.gapOut * 2
        color: Theme.surface
        radius: Theme.radius
        border.color: Theme.accent
        border.width: Theme.borderWidth
        focus: true
        Accessible.role: Accessible.ToolBar
        Accessible.name: "Editing the bar"

        Keys.onPressed: function (e) {
            var shift = (e.modifiers & Qt.ShiftModifier) !== 0;
            var c = panel.current();
            if (e.key === Qt.Key_Z && (e.modifiers & Qt.ControlModifier)) {
                BarLayout.undo();
                e.accepted = true;
                return;
            }
            switch (e.key) {
            case Qt.Key_Escape:
                BarLayout.stopEdit();
                break;
            case Qt.Key_Left:
            case Qt.Key_Right:
                var dir = e.key === Qt.Key_Left ? -1 : 1;
                if (shift && c !== null)
                    BarLayout.move(c.zone, c.index, dir);
                else
                    panel.select(dir);
                break;
            case Qt.Key_Plus:
            case Qt.Key_Equal:
                panel.resize(1);
                break;
            case Qt.Key_Minus:
                panel.resize(-1);
                break;
            case Qt.Key_Return:
            case Qt.Key_Enter:
                if (c !== null)
                    panel.bar.openSettings(c.key);
                else
                    return;
                break;
            case Qt.Key_Delete:
            case Qt.Key_Backspace:
                if (c !== null)
                    BarLayout.remove(c.zone, c.index);
                break;
            case Qt.Key_A:
                panel.addIsland();
                break;
            case Qt.Key_S:
                BarLayout.editorOpen = true;
                break;
            default:
                return;
            }
            e.accepted = true;
        }

        ColumnLayout {
            id: col
            x: Theme.gapOut
            y: Theme.gapOut
            spacing: Theme.gapIn

            RowLayout {
                spacing: Theme.gapOut
                UqText {
                    text: "Editing the bar"
                    baseBold: true
                }
                UqText {
                    text: BarLayout.editorOpen ? "Choose an island in the list to set it up. Close the list to move islands on the bar."
                        : "Drag an island to move it, drag its edge to resize it, click it for its settings."
                    color: Theme.textMuted
                }
            }
            UqText {
                // The dialog has the keyboard while it is open: these keys are for after.
                visible: !BarLayout.editorOpen
                text: "← → choose   Shift+← → move   + − size   Enter settings   Delete remove   A add   S all settings   Ctrl+Z undo   Esc done"
                color: Theme.textMuted
            }
            UqText {
                visible: panel.hiddenCount > 0
                text: panel.hiddenCount === 1 ? "1 island doesn't fit on this screen. Make others smaller or remove some."
                    : panel.hiddenCount + " islands don't fit on this screen. Make others smaller or remove some."
                color: Theme.warning
            }
            UqText {
                visible: BarLayout.error !== ""
                text: BarLayout.error
                color: Theme.error
            }
            RowLayout {
                spacing: Theme.gapIn
                MenuRow {
                    id: addButton
                    // The dialog has its own list to add from.
                    visible: !BarLayout.editorOpen
                    text: "Add an Island…"
                    activeFocusOnTab: false
                    onActivated: panel.addIsland()
                }
                MenuRow {
                    objectName: "editAllSettings"
                    text: BarLayout.editorOpen ? "Close the list" : "All settings…"
                    detail: BarLayout.editorOpen ? "Esc" : "S"
                    activeFocusOnTab: false
                    onActivated: BarLayout.editorOpen = !BarLayout.editorOpen
                }
                MenuRow {
                    objectName: "editUndo"
                    text: "Undo"
                    detail: "Ctrl+Z"
                    activeFocusOnTab: false
                    enabled: BarLayout.canUndo
                    opacity: enabled ? 1 : 0.4
                    onActivated: BarLayout.undo()
                }
                Item {
                    Layout.fillWidth: true
                }
                MenuRow {
                    objectName: "editDone"
                    text: "Done"
                    detail: BarLayout.editorOpen ? "" : "Esc"
                    activeFocusOnTab: false
                    onActivated: BarLayout.stopEdit()
                }
            }
        }
    }

    onVisibleChanged: if (visible) box.forceActiveFocus()

    // The Bar editor closed: the keys are the panel's again.
    Connections {
        target: BarLayout
        function onEditorOpenChanged() {
            if (!BarLayout.editorOpen && panel.visible) {
                panel.remap = true;
                refocus.restart();
            }
        }
    }
    Timer {
        id: refocus
        interval: 120
        onTriggered: panel.remap = false
    }
}
