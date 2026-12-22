import QtQuick
import Quickshell.Widgets
import "../core"
import "../logic/switcher.js" as S

// One window in the overview: its picture, with its icon and title along the bottom. A click goes
// to it, a middle click or its × closes it, a drag carries it to another workspace.
UqPick {
    id: tile

    required property var win
    signal hoveredIn()
    signal activated()
    signal closed()
    // Dragged to (x, y) of the board, and let go there.
    signal dropped(real x, real y)
    signal draggedTo(real x, real y)

    readonly property bool dragging: mouse.dragging
    readonly property int pad: Math.max(3, Math.round(Theme.gapIn * 0.8))
    // A narrow tile has room for the icon only.
    readonly property bool roomy: width > Theme.fontSize * 9
    hovered: mouse.containsMouse || closeMouse.containsMouse
    rest: Theme.surfaceAlt
    focused: selected
    z: dragging ? 10 : 1
    opacity: dragging ? 0.85 : 1
    transform: Translate { x: mouse.dx; y: mouse.dy }
    Accessible.role: Accessible.Button
    Accessible.name: S.label(win)

    ClippingRectangle {
        anchors.fill: parent
        anchors.margins: tile.pad
        radius: Theme.radiusInner
        color: Theme.bg

        WindowShot {
            anchors.fill: parent
            toplevel: WindowList.toplevel(tile.win.address)
            icon: tile.win.icon
            aspect: tile.win.w > 0 && tile.win.h > 0 ? tile.win.w / tile.win.h : 1.6
            live: tile.selected && !tile.dragging
        }
        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: Math.round(Theme.fontSize * 2.4)
            color: Theme.seeThrough(Theme.surface, 0.88)
            Row {
                anchors.fill: parent
                anchors.leftMargin: Theme.gapIn
                anchors.rightMargin: Theme.gapIn
                spacing: Theme.gapIn
                IconImage {
                    id: badge
                    anchors.verticalCenter: parent.verticalCenter
                    implicitSize: Math.round(Theme.fontSize * 1.6)
                    source: tile.win.icon
                }
                UqText {
                    visible: tile.roomy
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - badge.width - parent.spacing
                    text: S.label(tile.win)
                }
            }
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        property bool dragging: false
        property real dx: 0
        property real dy: 0
        property point from: Qt.point(0, 0)
        cursorShape: dragging ? Qt.ClosedHandCursor : Qt.ArrowCursor
        // Positions in the board, which stays put while the tile moves.
        function place(m) { return mapToItem(tile.parent, m.x, m.y); }
        onContainsMouseChanged: if (containsMouse) tile.hoveredIn()
        onPressed: function (m) { from = place(m); }
        onPositionChanged: function (m) {
            if (!(pressedButtons & Qt.LeftButton))
                return;
            var p = place(m);
            if (!dragging && Math.max(Math.abs(p.x - from.x), Math.abs(p.y - from.y)) < Theme.gapIn * 2)
                return;
            dragging = true;
            dx = p.x - from.x;
            dy = p.y - from.y;
            tile.draggedTo(p.x, p.y);
        }
        onReleased: function (m) {
            if (!dragging)
                return;
            var p = place(m);
            letGo();
            tile.dropped(p.x, p.y);
        }
        onCanceled: letGo()
        function letGo() {
            tile.draggedTo(-1, -1);
            dx = dy = 0;
            // After the click this release also makes, which must not switch.
            Qt.callLater(function () { mouse.dragging = false; });
        }
        onClicked: function (m) {
            if (dragging)
                return;
            if (m.button === Qt.MiddleButton)
                tile.closed();
            else
                tile.activated();
        }
    }
    Rectangle {
        anchors { top: parent.top; right: parent.right; margins: tile.pad + 3 }
        width: Math.round(Theme.fontSize * 1.9)
        height: width
        radius: width / 2
        visible: tile.hovered && !tile.dragging
        color: closeMouse.containsMouse ? Theme.error : Theme.surface
        UqText {
            anchors.centerIn: parent
            text: "✕"
            color: closeMouse.containsMouse ? Theme.bg : Theme.text
        }
        // uq-nav: Ctrl+W closes the highlighted window (Board.qml)
        MouseArea {
            id: closeMouse
            anchors.fill: parent
            hoverEnabled: true
            Accessible.role: Accessible.Button
            Accessible.name: "Close " + S.label(tile.win)
            onClicked: tile.closed()
        }
    }
}
