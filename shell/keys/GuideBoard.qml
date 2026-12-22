pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/shortcuts.js" as K

// The guide's card (ShortcutGuide.qml loads it while it is open): the search field, and the
// shortcuts in columns by group.
UqCard {
    id: root

    // uqd's ListBinds, or null until it has answered.
    property var list: null
    property string problem: ""
    property real roomW: 1280
    property real roomH: 720
    property string query: ""

    readonly property var all: K.groups(list)
    readonly property var found: K.filter(all, query)
    readonly property real columnW: Math.round(Theme.fontSize * 30)
    readonly property int fit: Math.max(1, Math.floor((roomW - Theme.gapOut * 4) / (columnW + Theme.gapOut * 2)))
    // The columns stay where they are while a search thins them out.
    readonly property int count: Math.min(3, fit)

    signal closed()
    signal change()

    function step(by) {
        flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, flick.contentY + by));
    }
    function key(ev) {
        switch (ev.key) {
        case Qt.Key_Escape:
            if (search.text !== "") {
                search.clear();
                root.query = "";
            } else {
                root.closed();
            }
            break;
        case Qt.Key_Down: root.step(Theme.fontSize * 4); break;
        case Qt.Key_Up: root.step(-Theme.fontSize * 4); break;
        case Qt.Key_PageDown: root.step(flick.height * 0.9); break;
        case Qt.Key_PageUp: root.step(-flick.height * 0.9); break;
        default: return;
        }
        ev.accepted = true;
    }
    Component.onCompleted: search.forceActiveFocus()

    objectName: "shortcutGuide"
    width: Math.min(roomW - Theme.gapOut * 2, count * (columnW + Theme.gapOut * 2) + Theme.gapOut * 2)
    // As tall as every shortcut needs, whatever the search has left: the card stays in place.
    height: Math.min(roomH * 0.9, head.height + Math.max(allHeight, Theme.fontSize * 8) + Theme.gapOut * 5)
    property real allHeight: 0
    Binding on allHeight {
        when: root.query === ""
        value: flick.contentHeight
        restoreMode: Binding.RestoreNone
    }

    // Swallow clicks on the card's own padding.
    MouseArea { anchors.fill: parent }

    RowLayout {
        id: head
        x: Theme.gapOut * 2
        y: Theme.gapOut * 2
        width: parent.width - Theme.gapOut * 4
        spacing: Theme.gapOut

        UqText {
            text: "Keyboard shortcuts"
            baseBold: true
            font.pixelSize: Math.round(Theme.fontSize * 1.3)
        }
        UqInput {
            id: search
            objectName: "shortcutSearch"
            Layout.fillWidth: true
            Layout.preferredHeight: Math.round(Theme.fontSize * 2.6)
            placeholder: "Type to find one"
            Accessible.name: "Find a shortcut"
            onEdited: function (text) { root.query = text; flick.contentY = 0; }
            onKeyed: function (ev) { root.key(ev); }
        }
        UqPick {
            id: changeButton
            objectName: "shortcutChange"
            Layout.preferredWidth: changeText.implicitWidth + Theme.gapOut * 2
            Layout.preferredHeight: search.Layout.preferredHeight
            hovered: changeMouse.containsMouse
            rest: Theme.surfaceAlt
            activeFocusOnTab: true
            Accessible.role: Accessible.Button
            Accessible.name: changeText.text
            Accessible.onPressAction: root.change()
            Keys.onReturnPressed: root.change()
            Keys.onSpacePressed: root.change()
            Keys.onEscapePressed: root.closed()
            UqText {
                id: changeText
                anchors.centerIn: parent
                text: "Change shortcuts"
            }
            MouseArea {
                id: changeMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: root.change()
            }
        }
    }

    UqText {
        anchors.centerIn: flick
        visible: root.found.length === 0 && text !== ""
        text: root.problem !== "" ? root.problem : root.list === null ? "" : "No shortcut matches"
        color: Theme.textMuted
    }

    Flickable {
        id: flick
        anchors { top: head.bottom; bottom: parent.bottom; left: head.left; right: head.right }
        anchors.topMargin: Theme.gapOut
        anchors.bottomMargin: Theme.gapOut
        contentHeight: cols.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollHint {
            id: bar
            parent: flick
            flick: flick
        }

        Row {
            id: cols
            spacing: Theme.gapOut * 2
            Repeater {
                model: K.columns(root.found, root.count)
                delegate: Column {
                    id: col
                    required property var modelData
                    width: (flick.width - bar.room - (root.count - 1) * cols.spacing) / root.count
                    spacing: Theme.gapOut
                    Repeater {
                        model: col.modelData
                        delegate: Column {
                            id: group
                            required property var modelData
                            width: col.width
                            spacing: Math.round(Theme.gapIn / 2)
                            UqText {
                                text: group.modelData.label
                                color: Theme.textMuted
                                baseBold: true
                                bottomPadding: Theme.gapIn
                            }
                            Repeater {
                                model: group.modelData.rows
                                delegate: Item {
                                    id: line
                                    required property var modelData
                                    width: group.width
                                    height: Math.round(Theme.fontSize * 2.1)
                                    Accessible.role: Accessible.StaticText
                                    Accessible.name: line.modelData.label + ": " + line.modelData.keys.join(" + ")
                                    UqText {
                                        anchors.verticalCenter: parent.verticalCenter
                                        width: parent.width - keys.width - Theme.gapOut
                                        text: line.modelData.label
                                        elide: Text.ElideRight
                                    }
                                    KeyCaps {
                                        id: keys
                                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                                        keys: line.modelData.keys
                                        own: line.modelData.own
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
