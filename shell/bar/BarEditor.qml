import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../core"
import "../logic/barlayout.js" as L
import "islands"
import "islandform"

// The Bar editor: edit mode's dialog, which opens with it (and again from the edit panel's
// Settings button or S) on the screen editing started on. Left: the islands on the bar, in order,
// and every island type that can still be added. Right: the chosen
// island's settings (IslandForm: size, text, what it shows) or "All islands": one size or text
// style for every island at once, and Reset. The screen below the bar is dimmed while it is open;
// the bar stays lit and live, so each change shows at once (BarLayout saves it at once). It holds
// the keyboard: Tab and Up/Down move, Enter acts, Ctrl+Z takes the last change back, Esc closes
// it (edit mode goes on until Done).
PanelWindow {
    id: win

    // The Bar this editor belongs to.
    property var bar: null
    property bool active: false
    // "island": the chosen island's settings; "all": the settings for every island.
    property string page: "island"

    readonly property bool shown: active && BarLayout.editorOpen && !Bridge.locked
    // Under the bar, so the bar stays lit.
    readonly property int below: WindowLook.gapTop + BarLayout.unit + Theme.gapIn

    screen: bar ? bar.screen : null
    visible: shown || scrim.opacity > 0
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "uq-bar-editor"
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }
    margins.top: below

    // Every island on the bar, in bar order.
    readonly property var order: L.order(BarLayout.layout, null).map(function (o) {
        var it = BarLayout.layout[o.zone][o.index];
        return { zone: o.zone, index: o.index, key: o.key, id: it.id };
    })
    readonly property var zoneNames: ({ start: "Left", center: "Centre", end: "Right" })
    readonly property var addable: L.addable(BarLayout.layout)

    // The chosen island, as IslandForm takes it; null when none is chosen.
    readonly property var selTarget: {
        for (var i = 0; i < order.length; i++)
            if (order[i].key === BarLayout.selected) {
                var o = order[i], slot = bar ? bar.slotFor(o.key) : null, it = BarLayout.layout[o.zone][o.index];
                return { zone: o.zone, index: o.index, id: o.id, size: slot ? slot.size : L.sizeOf(it), units: slot ? slot.units : L.unitsOf(it) };
            }
        return null;
    }
    readonly property var selSlot: selTarget && bar ? bar.slotFor(BarLayout.selected) : null

    function close() {
        BarLayout.editorOpen = false;
    }
    // Choose island `key`, showing its settings.
    function choose(key) {
        BarLayout.selected = key;
        page = "island";
    }
    // A type under "Add to the bar": it joins the right zone's end, chosen, so its settings
    // (and its zone, under "Place on the bar") show at once.
    function pickType(id) {
        if (L.add(BarLayout.layout, id, "end") === null)
            return;
        choose(L.key("end", BarLayout.layout.end.length));
        BarLayout.add(id, "end");
    }
    onShownChanged: {
        if (shown) {
            if (BarLayout.selected === "" && order.length > 0)
                BarLayout.selected = order[0].key;
            page = "island";
            panelBox.forceActiveFocus();
        }
    }

    // The dim: everything below the bar, a click on it closes the dialog.
    Rectangle {
        id: scrim
        anchors.fill: parent
        color: "black"
        opacity: win.shown ? 0.38 : 0
        Behavior on opacity {
            enabled: !Settings.reduceMotion
            NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
        }
        MouseArea {
            anchors.fill: parent
            onClicked: win.close()
        }
    }

    Rectangle {
        id: panelBox
        // Above the edit panel at the bottom of the screen.
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Theme.gapOut * 2
        width: Math.min(parent.width - Theme.gapOut * 4, Theme.fontSize * 66)
        height: Math.min(parent.height - Theme.gapOut * 2 - Theme.fontSize * 10, Theme.fontSize * 58)
        color: Theme.surface
        radius: Theme.radius
        border.color: Theme.accent
        border.width: Theme.borderWidth
        focus: true
        visible: win.shown
        Accessible.role: Accessible.Dialog
        Accessible.name: "Bar islands"
        Keys.onEscapePressed: win.close()
        Keys.onPressed: function (e) {
            if (e.key === Qt.Key_Z && (e.modifiers & Qt.ControlModifier)) {
                BarLayout.undo();
                e.accepted = true;
            }
        }
        // A click inside must not reach the scrim.
        MouseArea {
            anchors.fill: parent
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn

            RowLayout {
                Layout.fillWidth: true
                UqText {
                    text: "Bar islands"
                    baseBold: true
                    Layout.fillWidth: true
                }
                UqText {
                    text: "Changes are saved as you make them."
                    color: Theme.textMuted
                }
                MenuRow {
                    objectName: "editorUndo"
                    text: "Undo"
                    detail: "Ctrl+Z"
                    enabled: BarLayout.canUndo
                    opacity: enabled ? 1 : 0.4
                    onActivated: BarLayout.undo()
                }
                MenuRow {
                    text: "Close"
                    detail: "Esc"
                    onActivated: win.close()
                }
            }
            UqText {
                visible: BarLayout.error !== ""
                text: BarLayout.error
                color: Theme.error
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: Theme.gapOut

                // --- left: what is on the bar, and what can be added ---
                FollowFlick {
                    id: leftFlick
                    Layout.preferredWidth: Theme.fontSize * 22
                    Layout.fillHeight: true
                    contentHeight: leftCol.implicitHeight

                    ColumnLayout {
                        id: leftCol
                        width: leftFlick.width - Theme.gapIn
                        spacing: 2

                        MenuRow {
                            Layout.fillWidth: true
                            text: "All islands"
                            detail: win.page === "all" ? "✓" : ""
                            Accessible.checkable: true
                            Accessible.checked: win.page === "all"
                            onActivated: win.page = "all"
                        }
                        UqText {
                            text: "On the bar"
                            color: Theme.textMuted
                            Layout.topMargin: Theme.gapIn
                        }
                        UqText {
                            visible: win.order.length === 0
                            text: "No islands. Add one below."
                            color: Theme.textMuted
                        }
                        Repeater {
                            model: win.order
                            delegate: MenuRow {
                                required property var modelData
                                readonly property bool chosen: win.page === "island" && BarLayout.selected === modelData.key
                                Layout.fillWidth: true
                                text: L.name(modelData.id)
                                detail: chosen ? "✓" : win.zoneNames[modelData.zone]
                                color: chosen ? Theme.surfaceAlt : (lit ? Theme.surfaceAlt : "transparent")
                                Behavior on color { ColorAnimation { duration: Motion.fast } }
                                Accessible.checkable: true
                                Accessible.checked: chosen
                                onActivated: win.choose(modelData.key)
                            }
                        }
                        UqText {
                            text: "Add to the bar"
                            color: Theme.textMuted
                            Layout.topMargin: Theme.gapIn * 2
                        }
                        UqText {
                            visible: win.addable.length === 0
                            text: "The bar is full."
                            color: Theme.textMuted
                        }
                        // What isn't on the bar yet (a separator can always be added): the
                        // islands that are have their row above.
                        Repeater {
                            model: win.addable
                            delegate: MenuRow {
                                required property var modelData
                                objectName: "editorAdd-" + modelData.id
                                Layout.fillWidth: true
                                text: modelData.name
                                detail: "Add"
                                Accessible.name: "Add " + modelData.name
                                onActivated: win.pickType(modelData.id)
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillHeight: true
                    width: Theme.borderWidth
                    color: Theme.border
                }

                // --- right: the chosen island's settings, or every island's ---
                FollowFlick {
                    id: rightFlick
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    contentHeight: rightCol.implicitHeight

                    ColumnLayout {
                        id: rightCol
                        width: rightFlick.width - Theme.gapIn
                        spacing: 2

                        UqText {
                            visible: win.page === "island" && win.selTarget === null
                            text: "Choose an island on the left to set it up, or add one."
                            color: Theme.textMuted
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        IslandForm {
                            id: form
                            visible: win.page === "island" && win.selTarget !== null
                            autoFocus: false
                            formWidth: rightCol.width
                            target: win.selTarget
                            anchorItem: win.selSlot
                            Layout.fillWidth: true
                            Layout.preferredHeight: visible ? implicitHeight : 0
                            Connections {
                                target: BarLayout
                                function onSelectedChanged() { form.reset(); }
                            }
                        }

                        AllOptions {
                            visible: win.page === "all"
                            order: win.order
                            Layout.fillWidth: true
                        }
                    }
                }
            }
        }
    }
}
