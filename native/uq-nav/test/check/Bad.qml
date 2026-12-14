import QtQuick

Item {
    MouseArea {
        anchors.fill: parent
        onClicked: console.log("open")
    }
    Rectangle {
        TapHandler { onTapped: console.log("tap") }
    }
    MouseArea { anchors.fill: parent; onDoubleClicked: { console.log("x") } }
}
