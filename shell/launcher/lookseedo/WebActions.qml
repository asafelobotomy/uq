pragma ComponentBehavior: Bound
// Under a typed web address: open it in the browser, or copy the address.
import QtQuick
import Quickshell
import "../../core"

Row {
    id: web
    // Passed in: the look=see>do_ window, the web row and where it is in the sections.
    property var root
    property var item
    property int group: -1

    objectName: "lookseedoWeb"
    spacing: Theme.gapIn
    leftPadding: Theme.gapIn + 24 + Theme.gapIn * 2

    Repeater {
        model: [{ id: "open", label: "Open in browser" }, { id: "copy", label: "Copy address" }]
        delegate: UqPick {
            id: chip
            required property var modelData
            width: chipLabel.implicitWidth + Theme.gapOut * 2
            height: 26
            hovered: chipMouse.containsMouse
            rest: Theme.surfaceAlt
            Accessible.role: Accessible.Button
            Accessible.name: modelData.label
            UqText {
                id: chipLabel
                anchors.centerIn: parent
                text: chip.modelData.label
                color: chip.ink
            }
            MouseArea {
                id: chipMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: {
                    if (chip.modelData.id === "open") {
                        web.root.activateClicked(web.group, 0);
                    } else if (web.item) {
                        // The row's id is the address that opens (http or https only).
                        Quickshell.clipboardText = String(web.item.id);
                        web.root.showCopied();
                    }
                }
            }
        }
    }
}
