// uq-qml 1.0.0
// A drop-down whose list marks a choice as uQ does: the current entry solid, the one under the
// pointer or the keyboard seen through. Needs UqMenuItem.qml beside it.
import QtQuick
import QtQuick.Controls

ComboBox {
    id: combo
    delegate: UqMenuItem {
        required property int index
        width: ListView.view ? ListView.view.width : implicitWidth
        text: combo.textAt(index)
        current: combo.currentIndex === index
        highlighted: combo.highlightedIndex === index
    }
}
