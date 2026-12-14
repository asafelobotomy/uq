import QtQuick

Item {
    // uq-nav: Return on the list opens the row
    MouseArea {
        anchors.fill: parent
        onClicked: console.log("open")
    }
    MouseArea {
        // uq-nav: drag handle; the arrows resize from the keyboard
        onClicked: console.log("x")
    }
    MouseArea { hoverEnabled: true; onPressed: console.log("drag start") }
    MouseArea { acceptedButtons: Qt.NoButton; onClicked: console.log("never") }
    MouseArea {
        Item { function onClicked() {} }
        Text { text: "onClicked: not code" }
    }
    UqTapArea { onActivated: console.log("ok") }
}
