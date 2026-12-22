import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/quickedit.js" as E

// One part of a quick-settings tab: it shows where and whether the person wants it (`quick.order`
// and `quick.hidden`). While quick settings is being edited it gets a line with its name, up and
// down, and Show or Hide; the part itself is dimmed and takes no clicks. Lives in a one-column
// GridLayout, which its row number sorts. Imports only core, so qmltestrunner can load it.
ColumnLayout {
    id: part

    required property string partId
    // The settings' lists, and whether the arranging is on.
    property var order: []
    property var hidden: []
    property bool editing: false
    default property alias content: body.data
    readonly property bool isHidden: E.isHidden(partId, hidden)
    signal orderChosen(var order)
    signal hiddenChosen(var hidden)

    Layout.row: E.placeOf(partId, order)
    Layout.column: 0
    Layout.fillWidth: true
    visible: editing || !isHidden
    spacing: Theme.gapIn

    function move(step) {
        var next = E.moved(part.partId, step, part.order);
        if (next !== null)
            part.orderChosen(next);
    }

    RowLayout {
        visible: part.editing
        Layout.fillWidth: true
        spacing: Theme.gapIn
        UqText {
            Layout.fillWidth: true
            text: E.NAMES[part.partId] || part.partId
            baseBold: true
            color: part.isHidden ? Theme.textMuted : Theme.text
        }
        UqChip {
            objectName: "up"
            label: "↑"
            said: "Move " + E.NAMES[part.partId] + " up"
            usable: E.moved(part.partId, -1, part.order) !== null
            onActivated: part.move(-1)
        }
        UqChip {
            objectName: "down"
            label: "↓"
            said: "Move " + E.NAMES[part.partId] + " down"
            usable: E.moved(part.partId, 1, part.order) !== null
            onActivated: part.move(1)
        }
        UqChip {
            objectName: "show"
            label: part.isHidden ? "Show" : "Hide"
            said: (part.isHidden ? "Show " : "Hide ") + E.NAMES[part.partId]
            onActivated: part.hiddenChosen(E.toggled(part.partId, part.hidden))
        }
    }
    ColumnLayout {
        id: body
        Layout.fillWidth: true
        visible: !(part.editing && part.isHidden)
        enabled: !part.editing
        opacity: part.editing ? 0.5 : 1
    }
}
