import QtQuick
import QtQuick.Layouts
import "../../core"

// One icon of the Status island (network, sound, battery, …): its children sit in a row, and a
// click asks for its dropdown (`clicked`). Lit while the pointer is on it or its dropdown is
// open. A middle click and the wheel are passed on for the icons that use them (mute, volume,
// next track).
Item {
    id: btn

    // What a screen reader calls it, with its reading ("Sound, 40%").
    property string name: ""
    // Its dropdown is the one open now.
    property bool open: false
    property int cell: 26
    default property alias content: inner.data
    signal clicked()
    signal middleClicked()
    signal wheeled(int delta)

    implicitWidth: inner.implicitWidth
    implicitHeight: cell
    Layout.preferredWidth: implicitWidth
    Layout.preferredHeight: cell
    Accessible.role: Accessible.Button
    Accessible.name: name
    Accessible.onPressAction: btn.clicked()

    Rectangle {
        anchors.centerIn: parent
        width: parent.width + 6
        height: Math.min(parent.height, 24)
        radius: Theme.radiusControl
        color: Theme.overlay
        opacity: btn.open || mouse.containsMouse ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Motion.fast } }
    }
    RowLayout {
        id: inner
        anchors.verticalCenter: parent.verticalCenter
        spacing: 4
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        anchors.leftMargin: -3
        anchors.rightMargin: -3
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        onClicked: function (m) {
            if (m.button === Qt.MiddleButton)
                btn.middleClicked();
            else
                btn.clicked();
        }
        onWheel: function (w) {
            if (w.angleDelta.y !== 0)
                btn.wheeled(w.angleDelta.y);
        }
    }
}
