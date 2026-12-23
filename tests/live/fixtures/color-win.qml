// A window of one plain colour with a word on it (scripts/overview-live.sh finds its picture by
// the colour). Run with
//   qml color-win.qml -- <name> <colour>
// F9 gives it another title, as a browser's next tab does.
import QtQuick
import QtQuick.Window

Window {
    readonly property var args: Qt.application.arguments
    width: 640
    height: 420
    visible: true
    title: args[args.length - 2]
    color: args[args.length - 1]
    Shortcut {
        sequence: "F9"
        onActivated: title = title + " again"
    }
    Text {
        anchors.centerIn: parent
        text: parent.Window.window ? parent.Window.window.title : ""
        font.pixelSize: 60
        color: "white"
    }
}
