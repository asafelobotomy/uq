import QtQuick
import "../logic/mark.js" as Mark

// The uQ mark (a Q whose bowl holds a u) in one colour, fitted to a square. The app menu button
// uses it; UqBackdrop draws the same mark through logic/mark.js.
Item {
    id: root

    property color color: Theme.accent

    implicitWidth: 18
    implicitHeight: 18

    Canvas {
        id: canvas
        readonly property real side: Math.min(width, height)
        anchors.fill: parent
        antialiasing: true
        onPaint: {
            var ctx = getContext("2d");
            ctx.reset();
            var f = Mark.fit(side);
            Mark.draw(ctx, f.cx + (width - side) / 2, f.cy + (height - side) / 2, f.r, f.lw, root.color);
        }
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
    }
    onColorChanged: canvas.requestPaint()
}
