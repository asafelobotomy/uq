// Clipboard history: where a click on it (and Super+Shift+V) opens the history. The same setting
// as Settings > Clipboard (`popup` in uqlip.toml).
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../clip"
import "../islands"

ColumnLayout {
    id: box

    // Passed in from IslandForm.qml.
    property var pop

    visible: pop.island === "clip"
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    UqText {
        text: "Open the history"
        color: Theme.textMuted
    }
    Repeater {
        model: box.visible ? [{ id: "centre", name: "In the centre of the screen" },
            { id: "island", name: "As a dropdown from this island" }] : []
        delegate: MenuRow {
            required property var modelData
            objectName: "clipPlace-" + modelData.id
            Layout.fillWidth: true
            text: modelData.name
            chosen: ClipState.popupPlace === modelData.id
            Accessible.checkable: true
            Accessible.checked: chosen
            onActivated: ClipState.setPopupPlace(modelData.id)
        }
    }
}
