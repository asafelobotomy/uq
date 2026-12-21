import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/clip.js" as C

// One entry in the clipboard history: its Ctrl+number, the text or thumbnail, and its age. The
// highlighted one has Copy, Pin and Forget in the age's place, so the mouse can do what the keys
// do. The first pinned and the first unpinned entry carry their group's heading (`heading`).
Item {
    id: row

    required property var entry
    required property int index
    property string heading: ""
    property bool selected: false
    property double now: 0
    property int rowHeight: 32
    property int headingHeight: 24
    signal pointed()
    signal activated()
    signal copyAsked()
    signal pinAsked()
    signal forgetAsked()

    implicitHeight: (heading !== "" ? headingHeight : 0) + rowHeight
    Accessible.role: Accessible.ListItem
    Accessible.name: C.label(entry, 200) + (entry.pinned ? ", pinned" : "")

    UqText {
        visible: row.heading !== ""
        x: Theme.gapIn * 2
        height: row.headingHeight
        verticalAlignment: Text.AlignVCenter
        text: row.heading
        baseSize: Theme.fontSize - 1
        baseBold: true
        color: Theme.textMuted
    }

    UqPick {
        id: pick
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: row.rowHeight
        selected: row.selected

        // Under the buttons, so a click on one of them doesn't also paste.
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onPositionChanged: row.pointed()
            onClicked: row.activated()
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: Theme.gapIn * 2
            anchors.rightMargin: Theme.gapIn * 2
            spacing: Theme.gapIn * 2

            Item {
                Layout.preferredWidth: Theme.fontSize + Theme.gapIn * 2
                Layout.fillHeight: true
                KeyHint {
                    visible: row.index < 9
                    anchors.centerIn: parent
                    key: String(row.index + 1)
                    ink: pick.inkMuted
                    frame: row.selected ? pick.inkMuted : Theme.border
                    Accessible.ignored: true
                }
            }
            Image {
                visible: row.entry.kind === "image"
                Layout.preferredWidth: row.rowHeight * 1.5
                Layout.preferredHeight: row.rowHeight - Theme.gapIn * 2
                source: row.entry.path !== "" ? "file://" + row.entry.path : ""
                fillMode: Image.PreserveAspectFit
                horizontalAlignment: Image.AlignLeft
                sourceSize.height: row.rowHeight
                asynchronous: true
                cache: false
            }
            UqText {
                Layout.fillWidth: true
                maximumLineCount: 1
                text: C.label(row.entry, 200)
                color: pick.ink
            }
            UqText {
                visible: !row.selected
                text: C.age(row.entry.created, row.now)
                color: pick.inkMuted
            }
            RowLayout {
                visible: row.selected
                spacing: Theme.gapIn
                ClipButton {
                    text: "Copy"
                    name: "Copy without pasting"
                    ink: pick.ink
                    frame: pick.inkMuted
                    onActivated: row.copyAsked()
                }
                ClipButton {
                    text: row.entry.pinned ? "Unpin" : "Pin"
                    ink: pick.ink
                    frame: pick.inkMuted
                    onActivated: row.pinAsked()
                }
                ClipButton {
                    text: "Forget"
                    ink: pick.ink
                    frame: pick.inkMuted
                    onActivated: row.forgetAsked()
                }
            }
        }
    }
}
