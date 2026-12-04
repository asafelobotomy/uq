// App menu, workspaces and dock; Status; System monitor: which of the island's parts show in the
// bar (logic/barparts.js), one switch each.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/barparts.js" as Parts
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop
    readonly property var parts: Parts.partsOf(pop.island)

    visible: parts.length > 0
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    UqText {
        text: "Show in the bar"
        color: Theme.textMuted
    }
    Repeater {
        model: box.parts
        delegate: MenuRow {
            required property var modelData
            readonly property bool on: Parts.on(box.pop.opts, modelData.id)
            objectName: "part-" + modelData.id
            Layout.fillWidth: true
            text: modelData.name
            detail: on ? "On" : "Off"
            Accessible.checkable: true
            Accessible.checked: on
            onActivated: {
                var next = Parts.withPart(box.pop.island, box.pop.opts, modelData.id, !on);
                if (next !== null)
                    BarLayout.setOptions(box.pop.island, next);
            }
        }
    }
    UqText {
        visible: text !== ""
        text: Parts.ALWAYS[box.pop.island] || ""
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
}
