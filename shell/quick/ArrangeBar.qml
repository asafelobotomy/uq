import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/quickedit.js" as E

// Beside the Settings button at the bottom of quick settings: Edit starts arranging its parts
// (QuickPart.qml). While arranging it says what to do and offers Done, and Put back once anything
// was moved or hidden. The panel saves; this only asks.
RowLayout {
    id: root

    property var order: []
    property var hidden: []
    property bool editing: false
    signal editingChosen(bool on)
    signal saveAsked(string key, var value)

    Layout.fillWidth: root.editing
    spacing: Theme.gapIn

    UqText {
        visible: root.editing
        Layout.fillWidth: true
        text: "Choose what each tab shows"
        color: Theme.textMuted
    }
    UqChip {
        visible: root.editing && E.changed(root.order, root.hidden)
        Layout.preferredHeight: 32
        label: "Put back"
        said: "Put quick settings back the way uQ has it"
        onActivated: {
            root.saveAsked("quick.order", []);
            root.saveAsked("quick.hidden", []);
        }
    }
    UqChip {
        objectName: "arrange"
        Layout.preferredHeight: 32
        label: root.editing ? "Done" : "Edit"
        said: root.editing ? "Finish arranging quick settings" : "Arrange quick settings"
        onActivated: root.editingChosen(!root.editing)
    }
}
