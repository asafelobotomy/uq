pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../session"
import "../logic/clip.js" as C
import "../osk"
import "parts"

// The clipboard history (uqlip): a panel with a search box and what was copied, newest first,
// pinned ones on top. It opens in the centre of the focused monitor, or (`popup = "island"` in
// uqlip's settings) as a dropdown from the bar's Clipboard island there; in the centre still when
// that monitor's bar doesn't show the island. Opened by SUPER+SHIFT+V, the bar island and
// `qs ipc call uq clip`.
//   Type            filters the list
//   Up / Down       move (PageUp / PageDown jump)
//   Enter           pastes the highlighted entry into the window you came from (Ctrl+Shift+V in
//                   terminals) and closes; clicking a row does the same
//   Ctrl+Enter      only puts it back on the clipboard, without pasting
//   Ctrl+1 .. 9     pastes that row
//   Ctrl+P          pins or unpins it       Delete   forgets it
//   Ctrl+Shift+Delete   forgets everything not pinned (no longer in the hint line, still works)
//   Esc             closes
// Top to bottom: the title with how many are kept and Pause, the search box, the list in a frame
// (pinned and recent under their own headings), the highlighted entry in full in a second frame
// (the first 1500 characters), and the keys. Text is shown as plain text (UqText).
PanelWindow {
    id: root

    readonly property bool shown: ClipState.open && !Bridge.locked
    property var openedOn: null
    readonly property var target: openedOn ? openedOn : screenFor(Hyprland.focusedMonitor)
    property string query: ""
    property int current: 0
    property double now: Date.now() / 1000
    // Searching asks uqlip, which looks at the whole of each text; without a query it is the list.
    readonly property var rows: query.trim() === "" ? ClipState.entries : ClipState.found
    readonly property var currentEntry: current >= 0 && current < rows.length ? rows[current] : null
    readonly property int rowHeight: Theme.fontSize * 2 + Theme.gapIn * 2
    readonly property int imageHeight: rowHeight * 2
    readonly property int headingHeight: Theme.fontSize + Theme.gapIn * 2
    // Room for everything kept, up to the cap below. Not the rows showing: the panel is centred,
    // so it would jump about while a search narrows them.
    readonly property int listHeight: C.listHeight(ClipState.entries, rowHeight, imageHeight, headingHeight, list.spacing)

    // The island the popup hangs from; null for the centre. Set just before the window shows.
    property var anchorItem: null
    readonly property bool dropped: anchorItem !== null
    readonly property int barBottom: WindowLook.gapTop + BarLayout.unit
    property real anchorX: 0
    // Follows `shown` once the place is settled, so the popup never shows a frame elsewhere.
    property bool placed: false

    visible: shown && placed
    anchors.top: dropped
    anchors.left: dropped
    margins.top: dropped ? barBottom + Theme.gapIn : 0
    margins.left: dropped ? C.dropX(anchorX, implicitWidth, screen ? screen.width : 1280, Theme.gapOut) : 0
    screen: target
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-clip"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand
    exclusionMode: ExclusionMode.Ignore
    implicitWidth: Theme.fontSize * 48
    implicitHeight: Math.min(Theme.fontSize * 50, target ? (dropped ? target.height - margins.top - Theme.gapOut : target.height * 0.9) : Infinity,
        Theme.gapOut * 2 + layout.spacing * 4 + header.implicitHeight + search.implicitHeight
        + Math.max(rowHeight * 3, listHeight) + Theme.gapIn * 2 + preview.implicitHeight + hints.implicitHeight)

    function screenFor(monitor) {
        if (!monitor)
            return null;
        var list = Quickshell.screens;
        for (var i = 0; i < list.length; i++)
            if (list[i].name === monitor.name)
                return list[i];
        return null;
    }

    function screenOf(island) {
        return island && island.QsWindow.window ? island.QsWindow.window.screen : null;
    }
    // The Clipboard island to hang from: the clicked one, else the one on `on`'s bar.
    function islandFor(on) {
        if (ClipState.popupPlace !== "island")
            return null;
        var list = ClipState.clicked ? [ClipState.clicked] : ClipState.islands;
        for (var i = 0; i < list.length; i++)
            if (list[i].shown && list[i].visible && list[i].width > 0
                    && (ClipState.clicked || on === null || screenOf(list[i]) === on))
                return list[i];
        return null;
    }
    function place() {
        openedOn = screenOf(ClipState.clicked) || screenFor(Hyprland.focusedMonitor);
        var item = islandFor(openedOn);
        if (item) {
            openedOn = screenOf(item);
            anchorX = WindowLook.edgeLeft + item.mapToItem(null, 0, 0).x;
        }
        anchorItem = item;
    }

    function activate(i) {
        if (i >= 0 && i < rows.length)
            ClipState.paste(rows[i].id);
    }
    function copyOnly(i) {
        if (i >= 0 && i < rows.length)
            ClipState.copy(rows[i].id);
    }
    function windowClass() {
        var t = Hyprland.activeToplevel;
        var o = t ? t.lastIpcObject : null;
        return o && typeof o.class === "string" ? o.class : "";
    }

    onShownChanged: {
        if (shown) {
            ClipState.targetClass = windowClass();
            // An island's popup, quick settings or the app menu goes first, as for any other
            // island: its focus grab ending later would take this popup down with it.
            if (Surfaces.open !== "closed")
                Surfaces.close();
            if (BarLayout.activePopup)
                BarLayout.activePopup.hide();
            place();
        }
        placed = shown;
        ClipState.search("");
        query = "";
        search.text = "";
        current = 0;
        now = Date.now() / 1000;
        if (shown)
            Qt.callLater(function () { search.forceActiveFocus(); });
    }
    onCurrentEntryChanged: ClipState.loadFull(currentEntry && currentEntry.kind === "text" ? currentEntry.id : -1)
    onRowsChanged: current = C.move(current, 0, rows.length) < 0 ? 0 : C.move(current, 0, rows.length)

    Connections {
        target: Bridge
        function onLockedChanged() {
            if (Bridge.locked)
                ClipState.hide();
        }
    }

    HyprlandFocusGrab {
        windows: [root]
        active: root.visible
        onCleared: ClipState.hide()
    }

    UqCard {
        anchors.fill: parent
        shown: root.shown
        Accessible.role: Accessible.Pane
        Accessible.name: "Clipboard history"
        focus: true
        Keys.onEscapePressed: ClipState.hide()

        ColumnLayout {
            id: layout
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn * 2

            RowLayout {
                id: header
                Layout.fillWidth: true
                spacing: Theme.gapIn * 2
                UqText {
                    text: "Clipboard"
                    baseSize: Theme.fontSize + 2
                    baseBold: true
                }
                UqText {
                    Layout.fillWidth: true
                    text: C.status(ClipState, root.query, root.rows.length)
                    color: ClipState.connected && ClipState.paused ? Theme.warning : Theme.textMuted
                }
                ClipButton {
                    visible: ClipState.connected
                    text: ClipState.paused ? "Resume" : "Pause"
                    name: ClipState.paused ? "Resume recording" : "Pause recording"
                    ink: ClipState.paused ? Theme.warning : Theme.text
                    frame: ClipState.paused ? Theme.warning : Theme.border
                    onActivated: ClipState.setPaused(!ClipState.paused)
                }
            }

            UqInput {
                id: search
                Layout.fillWidth: true
                implicitHeight: Theme.fontSize * 2 + 6
                placeholder: "Search what you copied"
                Accessible.name: "Search the clipboard history"
                onEdited: text => { root.query = text; root.current = 0; ClipState.search(text); }
                onAccepted: root.activate(root.current)
                onKeyed: event => {
                    var ctrl = (event.modifiers & Qt.ControlModifier) !== 0;
                    var shift = (event.modifiers & Qt.ShiftModifier) !== 0;
                    if (event.key === Qt.Key_Down) {
                        root.current = C.move(root.current, 1, root.rows.length);
                    } else if (event.key === Qt.Key_Up) {
                        root.current = C.move(root.current, -1, root.rows.length);
                    } else if (event.key === Qt.Key_PageDown) {
                        root.current = C.move(root.current, 8, root.rows.length);
                    } else if (event.key === Qt.Key_PageUp) {
                        root.current = C.move(root.current, -8, root.rows.length);
                    } else if (event.key === Qt.Key_Escape) {
                        ClipState.hide();
                    } else if (ctrl && (event.key === Qt.Key_Return || event.key === Qt.Key_Enter)) {
                        root.copyOnly(root.current);
                    } else if (ctrl && !shift && C.indexForDigit(event.text) >= 0) {
                        root.activate(C.indexForDigit(event.text));
                    } else if (ctrl && event.key === Qt.Key_P && root.rows.length > 0) {
                        var e = root.rows[root.current];
                        ClipState.pin(e.id, !e.pinned);
                    } else if (event.key === Qt.Key_Delete && ctrl && shift) {
                        ClipState.clear();
                    } else if (event.key === Qt.Key_Delete && root.rows.length > 0) {
                        ClipState.remove(root.rows[root.current].id);
                    } else {
                        return;
                    }
                    event.accepted = true;
                }
            }

            Rectangle {
                id: well
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: Theme.radiusControl
                color: Theme.bg
                border.color: Theme.border
                border.width: 1

                UqText {
                    visible: root.rows.length === 0
                    anchors.fill: parent
                    anchors.margins: Theme.gapOut
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    color: Theme.textMuted
                    wrapMode: Text.WordWrap
                    text: !ClipState.connected ? "uqlip isn't running."
                        : (root.query !== "" ? "Nothing matches." : "Nothing copied yet.")
                }

                ListView {
                    id: list
                    visible: root.rows.length > 0
                    anchors.fill: parent
                    anchors.margins: Theme.gapIn
                    anchors.rightMargin: Theme.gapIn + (more.needed ? more.width + 2 : 0)
                    clip: true
                    spacing: 2
                    model: root.rows
                    currentIndex: root.current
                    highlightFollowsCurrentItem: true
                    boundsBehavior: Flickable.StopAtBounds
                    delegate: ClipRow {
                        id: row
                        required property var modelData
                        width: ListView.view.width
                        entry: modelData
                        heading: C.heading(root.rows, index)
                        selected: index === root.current
                        now: root.now
                        rowHeight: modelData.kind === "image" ? root.imageHeight : root.rowHeight
                        headingHeight: root.headingHeight
                        onPointed: root.current = index
                        onActivated: root.activate(index)
                        onCopyAsked: root.copyOnly(index)
                        onPinAsked: ClipState.pin(modelData.id, !modelData.pinned)
                        onForgetAsked: ClipState.remove(modelData.id)
                    }
                }
                ScrollHint {
                    id: more
                    flick: list
                }
            }

            ClipPreview {
                id: preview
                visible: root.currentEntry !== null
                Layout.fillWidth: true
                entry: root.currentEntry
                fullText: ClipState.fullText
                now: root.now
            }

            Flow {
                id: hints
                Layout.fillWidth: true
                spacing: Theme.gapIn * 2
                KeyHint { key: "Enter"; does: "Paste" }
                KeyHint { key: "Ctrl+1…9"; does: "Row" }
                KeyHint { key: "Ctrl+Enter"; does: "Copy" }
                KeyHint { key: "Ctrl+P"; does: "Pin" }
                KeyHint { key: "Del"; does: "Forget" }
                KeyHint { key: "Esc"; does: "Close" }
            }
        }
    }

    // A controller's d-pad steps over what is in here.
    PanelWalker {
        window: root
        active: root.visible
    }
}
