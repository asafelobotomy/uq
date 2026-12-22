// What the app says about itself, on its tab: how far a job has got, as a line along the bottom
// edge, and a count over the icon's lower corner. Fills the tab; takes no clicks. Imports only
// core, so qmltestrunner can load it.
import QtQuick
import "../../core"
import "../../logic/badges.js" as Badges

Item {
    id: mark

    // The app's entry in Bridge.badges, or null.
    property var badge: null
    // The tab's icon, which the count sits on.
    property Item iconItem: null
    readonly property string count: Badges.countText(badge)
    readonly property real progress: Badges.progressOf(badge)

    anchors.fill: parent

    Rectangle {
        objectName: "progressTrack"
        visible: mark.progress >= 0
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.leftMargin: Theme.radiusControl
        anchors.rightMargin: Theme.radiusControl
        anchors.bottomMargin: 1
        height: 3
        radius: 1.5
        color: Theme.overlay
        Rectangle {
            objectName: "progressDone"
            height: parent.height
            radius: parent.radius
            width: Math.max(parent.height, parent.width * Math.max(0, mark.progress))
            color: Theme.accent
            Behavior on width {
                enabled: !Settings.reduceMotion
                NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
            }
        }
    }
    Rectangle {
        objectName: "count"
        visible: mark.count !== ""
        readonly property point at: mark.iconItem
            ? mark.mapFromItem(mark.iconItem, mark.iconItem.width, mark.iconItem.height) : Qt.point(0, 0)
        width: Math.max(height, number.implicitWidth + 6)
        height: number.implicitHeight
        radius: height / 2
        x: Math.min(mark.width - width, at.x - width * 0.6)
        y: Math.min(mark.height - height, at.y - height * 0.7)
        color: Theme.accent
        border.width: 1
        border.color: Theme.surface
        UqText {
            id: number
            anchors.centerIn: parent
            text: mark.count
            color: Theme.accentText
            font.pixelSize: Math.max(9, Theme.fontSize - 4)
            baseBold: true
        }
    }
}
