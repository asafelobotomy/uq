// Where the island sits: its zone (Left, Centre, Right), one step left or right, and off the bar.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/barlayout.js" as L
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop
    readonly property var zones: [{ id: "start", name: "Left" }, { id: "center", name: "Centre" }, { id: "end", name: "Right" }]

    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    UqText {
        text: "Place on the bar"
        color: Theme.textMuted
    }
    Flow {
        spacing: 2
        Layout.fillWidth: true
        Repeater {
            model: box.zones
            delegate: MenuRow {
                required property var modelData
                readonly property bool here: box.pop.target !== null && box.pop.target.zone === modelData.id
                objectName: "zone-" + modelData.id
                text: modelData.name
                detail: here ? "✓" : ""
                Accessible.checkable: true
                Accessible.checked: here
                onActivated: {
                    var t = box.pop.target;
                    if (t === null || here)
                        return;
                    // BarLayout moves the selection with it, which the dialog's form follows.
                    if (BarLayout.moveZone(t.zone, t.index, modelData.id))
                        box.pop.moved();
                }
            }
        }
    }
    MenuRow {
        Layout.fillWidth: true
        visible: box.pop.target !== null && L.canMove(BarLayout.layout, box.pop.target.zone, box.pop.target.index, -1)
        text: "Move left"
        detail: "Shift+←"
        onActivated: {
            BarLayout.move(box.pop.target.zone, box.pop.target.index, -1);
            box.pop.dismissed();
        }
    }
    MenuRow {
        Layout.fillWidth: true
        visible: box.pop.target !== null && L.canMove(BarLayout.layout, box.pop.target.zone, box.pop.target.index, 1)
        text: "Move right"
        detail: "Shift+→"
        onActivated: {
            BarLayout.move(box.pop.target.zone, box.pop.target.index, 1);
            box.pop.dismissed();
        }
    }
    MenuRow {
        objectName: "formRemove"
        Layout.fillWidth: true
        text: "Remove from the bar"
        detail: "Delete"
        onActivated: {
            if (box.pop.target)
                BarLayout.remove(box.pop.target.zone, box.pop.target.index);
            box.pop.dismissed();
        }
    }
}
