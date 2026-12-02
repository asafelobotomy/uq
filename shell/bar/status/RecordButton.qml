import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../services"
import "../../logic/record.js" as R

// The Status island's recording button, there while `uq-record` is recording (on every bar, at
// every size): a red dot, the time so far and a stop square (nothing animates, so the
// bar costs no frames while it records). A click stops the recording (as
// Shift+Print does) and the preview card then shows the video.
StatusButton {
    id: btn
    objectName: "recordButton"
    visible: Recording.active
    name: R.spoken(Recording.elapsedMs)
    onClicked: Recording.stop()

    Rectangle {
        Layout.preferredWidth: 10
        Layout.preferredHeight: 10
        Layout.leftMargin: 2
        radius: 5
        color: Theme.error
    }
    UqText {
        text: R.clock(Recording.elapsedMs)
    }
    Rectangle {
        // The stop square.
        Layout.preferredWidth: 9
        Layout.preferredHeight: 9
        Layout.rightMargin: 2
        radius: 1
        color: Theme.text
    }
}
