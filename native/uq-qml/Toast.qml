// uq-qml 1.2.0
// A short message at the bottom of the window that fades out by itself: `toast.show(text)`. One
// that says something failed has a "Copy to clipboard" button (UqCopy, from uq-copy) and stays
// while the pointer is on it.
import QtQuick
import QtQuick.Controls

Rectangle {
    id: toast
    function show(text) {
        label.text = text;
        opacity = 1;
        hide.restart();
    }
    readonly property string text: label.text
    parent: Overlay.overlay
    anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
    y: parent ? parent.height - height - 48 : 0
    z: 100
    // "Couldn't save: …", "The plugin change didn't work", "The export failed", "<name>: <error>".
    readonly property bool failure: /^(Couldn't|Can't)|failed|didn't|: /.test(label.text)
    width: Math.min(label.implicitWidth + 32 + (failure ? copy.width + 8 : 0), (parent ? parent.width : 400) - 40)
    height: label.implicitHeight + 18
    radius: Theme.radius
    color: Theme.overlay
    border.color: Theme.border
    opacity: 0
    visible: opacity > 0
    Behavior on opacity { NumberAnimation { duration: Theme.motionSlow; easing.type: Theme.easing } }
    HoverHandler { id: hover }
    Label {
        id: label
        textFormat: Text.PlainText
        anchors.verticalCenter: parent.verticalCenter
        x: 16
        width: Math.min(implicitWidth, toast.width - 32 - (toast.failure ? copy.width + 8 : 0))
        wrapMode: Text.Wrap
        color: Theme.text
        font.family: Theme.fontUi
        font.pointSize: Theme.bodySize
    }
    UqCopy {
        id: copy
        objectName: "toastCopy"
        anchors.verticalCenter: parent.verticalCenter
        anchors.right: parent.right
        anchors.rightMargin: 10
        copyText: toast.failure ? label.text : ""
    }
    Timer {
        id: hide
        interval: toast.failure ? 6000 : 3500
        onTriggered: hover.hovered ? restart() : (toast.opacity = 0)
    }
}
