import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../core"
import "../logic/switcher.js" as S

// One window in the switcher: its app's icon, its title and where it is. Highlighted the way
// every uQ menu marks its choice (UqPick); the pointer over it moves the highlight, a click picks.
UqPick {
    id: card

    // { address, title, cls, ws, minimised, icon }
    required property var win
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

        IconImage {
            Layout.alignment: Qt.AlignHCenter
            Layout.preferredWidth: card.iconSize
            Layout.preferredHeight: card.iconSize
            implicitSize: card.iconSize
            source: card.win.icon
        }
        UqText {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            maximumLineCount: 2
            wrapMode: Text.Wrap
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
