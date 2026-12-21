import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/clip.js" as C

// The highlighted entry in full, in a frame of its own under the list: the text with its line
// breaks, or the picture. Its height never depends on the entry, so the popup keeps still while
// the highlight moves.
Rectangle {
    id: pane

    property var entry: null
    // The whole text once uqlip has sent it; the entry's one-line preview stands in until then.
    property string fullText: ""
    property double now: 0
    readonly property bool isImage: entry !== null && entry.kind === "image"

    implicitHeight: Theme.fontSize * 9
    radius: Theme.radiusControl
    color: Theme.bg
    border.color: Theme.border
    border.width: 1

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.gapIn * 2
        spacing: Theme.gapIn

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.gapIn * 2
            UqText {
                Layout.fillWidth: true
                text: "Preview"
                baseSize: Theme.fontSize - 1
                baseBold: true
                color: Theme.textMuted
            }
            UqText {
                text: C.details(pane.entry, pane.now)
                baseSize: Theme.fontSize - 1
                color: Theme.textMuted
            }
        }
        UqText {
            visible: !pane.isImage
            Layout.fillWidth: true
            Layout.fillHeight: true
            wrapMode: Text.Wrap
            text: pane.fullText !== "" ? pane.fullText : (pane.entry ? pane.entry.preview : "")
            Accessible.ignored: true
        }
        Image {
            visible: pane.isImage
            Layout.fillWidth: true
            Layout.fillHeight: true
            source: pane.isImage && pane.entry.path !== "" ? "file://" + pane.entry.path : ""
            fillMode: Image.PreserveAspectFit
            horizontalAlignment: Image.AlignLeft
            sourceSize.height: Theme.fontSize * 12
            asynchronous: true
            cache: false
        }
    }
}
