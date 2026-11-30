import QtQuick
import "../../core"
import "../../widgets"

// The widgets from other apps that didn't fit the Status island, listed under its "…" button:
// each one's icon and name. A widget that hid itself has no row.
Column {
    id: list

    // The widgets (WidgetHost's `overflow`) and the icon size the island draws them at.
    property var overflow: []
    property int cell: 26

    spacing: Theme.gapIn
    Repeater {
        model: list.overflow
        delegate: Row {
            id: orow
            required property var modelData
            spacing: Theme.gapIn * 2
            visible: !oslot.hiddenByWidget
            Slot {
                id: oslot
                kind: "bar"
                cell: list.cell
                widget: orow.modelData
            }
            UqText {
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, 220)
                text: orow.modelData.name
            }
        }
    }
}
