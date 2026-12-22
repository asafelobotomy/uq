import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../core"
import "../overview"
import "../logic/switcher.js" as S

// One window in the switcher: its picture (its app's icon until there is one), its title and where
// it is. Highlighted the way
// every uQ menu marks its choice (UqPick); the pointer over it moves the highlight, a click picks.
UqPick {
    id: card

    // { address, title, cls, ws, minimised, icon }
    required property var win
    // Take the windows' pictures; the highlighted one moves.
    property bool pictures: false
    signal hoveredIn()
    signal activated()

    readonly property int iconSize: Math.round(Theme.fontSize * 4)
    hovered: mouse.containsMouse
    focused: selected
    Accessible.role: Accessible.Button
    Accessible.name: S.label(win)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.gapIn * 2
        spacing: Theme.gapIn

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            WindowShot {
                id: shot
                readonly property real fitW: Math.min(parent.width, parent.height * aspect)
                anchors.centerIn: parent
                width: shows ? fitW : parent.width
                height: shows ? fitW / aspect : parent.height
                toplevel: WindowList.toplevel(card.win.address)
                icon: card.win.icon
                iconSize: card.iconSize
                aspect: card.win.w > 0 && card.win.h > 0 ? card.win.w / card.win.h : 1.6
                wanted: card.pictures
                live: card.selected
            }
            // Which app it is, on the picture's corner.
            IconImage {
                visible: shot.shows
                anchors { right: shot.right; bottom: shot.bottom; margins: Theme.gapIn }
                implicitSize: Math.round(Theme.fontSize * 2)
                source: card.win.icon
            }
        }
        UqText {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            maximumLineCount: 1
            text: S.label(card.win)
            color: card.ink
        }
        UqText {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            visible: text !== ""
            baseSize: Math.max(1, Theme.fontSize - 1)
            text: S.where(card.win)
            color: card.inkMuted
        }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onContainsMouseChanged: if (containsMouse) card.hoveredIn()
        onClicked: card.activated()
    }
}
