pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/quickui.js" as U

// The Sound group's device chooser: a header naming the device in use that opens the list of
// devices of its kind; a click on one makes it the default (`chosen`). Hidden when there are no
// devices. Pipewire labels are untrusted: UqText only, one line, elided.
ColumnLayout {
    id: picker

    // Pipewire nodes of one kind, and the default one (or null).
    property var nodes: []
    property var current: null
    // "output" or "input": the word the header and screen readers use.
    property string kind: "output"
    property bool expanded: false
    signal chosen(var node)

    visible: nodes.length > 0
    spacing: Theme.gapIn

    UqPick {
        Layout.fillWidth: true
        implicitHeight: 28
        hovered: headerMouse.containsMouse
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: (picker.expanded ? "Hide " + picker.kind + " devices, current: "
            : "Choose " + picker.kind + " device, current: ")
            + (picker.current ? U.nodeLabel(picker.current) : "none")
        Accessible.onPressAction: picker.expanded = !picker.expanded
        Keys.onSpacePressed: picker.expanded = !picker.expanded
        Keys.onReturnPressed: picker.expanded = !picker.expanded

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: Theme.gapIn * 2
            anchors.rightMargin: Theme.gapIn * 2
            spacing: Theme.gapIn
            UqText {
                Layout.fillWidth: true
                maximumLineCount: 1
                text: picker.current ? U.nodeLabel(picker.current) : "Choose " + picker.kind
            }
            UqText {
                text: picker.expanded ? "▴" : "▾"
                color: Theme.textMuted
            }
        }
        MouseArea {
            id: headerMouse
            anchors.fill: parent
            hoverEnabled: true
            onClicked: picker.expanded = !picker.expanded
        }
    }
    Repeater {
        model: picker.expanded ? picker.nodes : []
        delegate: UqPick {
            id: devRow
            required property var modelData
            readonly property bool current: picker.current === modelData
            readonly property string label: U.nodeLabel(modelData)
            Layout.fillWidth: true
            implicitHeight: 26
            selected: current
            hovered: devMouse.containsMouse
            activeFocusOnTab: true
            Accessible.role: Accessible.RadioButton
            Accessible.checkable: true
            Accessible.checked: current
            Accessible.name: (picker.kind === "input" ? "Input device " : "Output device ") + label
            Accessible.onPressAction: picker.chosen(devRow.modelData)
            Keys.onSpacePressed: picker.chosen(devRow.modelData)
            Keys.onReturnPressed: picker.chosen(devRow.modelData)

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.gapIn * 4
                anchors.rightMargin: Theme.gapIn * 2
                spacing: Theme.gapIn
                UqText {
                    Layout.preferredWidth: 12
                    text: devRow.current ? "●" : ""
                    color: devRow.selected ? devRow.ink : Theme.accent
                }
                UqText {
                    Layout.fillWidth: true
                    maximumLineCount: 1
                    text: devRow.label
                    color: devRow.current ? devRow.ink : Theme.textMuted
                }
            }
            MouseArea {
                id: devMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: picker.chosen(devRow.modelData)
            }
        }
    }
}
