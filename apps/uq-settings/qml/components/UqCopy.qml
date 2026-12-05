import QtQuick
import QtQuick.Controls
import org.kde.kirigami as Kirigami

// "Copy to clipboard" for an error, a problem code or an id in uQ Settings, the same button as
// the shell's and the apps' (native/uq-copy/UqCopy.qml; uq-core's native_consts test holds them
// together), drawn with Kirigami's colours. ErrorCard, RuleMessage and ProfileMessage carry it.
AbstractButton {
    id: copy

    // What goes on the clipboard: the whole message, its code and id, as plain text.
    property string copyText: ""
    // The colour of the drawing at rest.
    property color ink: Kirigami.Theme.disabledTextColor
    // How long the tick shows, in ms.
    property int tickFor: 1500
    // On for a moment after a copy.
    readonly property bool copied: tick.running

    // Put `copyText` on the clipboard now; false when there was nothing to copy.
    function copyNow() {
        if (copy.copyText === "")
            return false;
        clip.text = copy.copyText;
        clip.selectAll();
        clip.copy();
        clip.text = "";
        tick.restart();
        return true;
    }

    text: copied ? "Copied" : "Copy to clipboard"
    visible: copyText !== ""
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    implicitWidth: Kirigami.Units.gridUnit + 6
    implicitHeight: implicitWidth
    padding: 0

    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.description: copyText
    ToolTip.visible: hovered && !pressed
    ToolTip.delay: 500
    ToolTip.text: text

    onClicked: copyNow()
    Keys.onReturnPressed: copyNow()
    Keys.onEnterPressed: copyNow()

    background: UqPick {
        hovered: copy.hovered
        focused: copy.visualFocus
    }
    contentItem: Canvas {
        id: glyph
        readonly property color pen: copy.copied ? Kirigami.Theme.positiveTextColor : copy.ink
        readonly property bool done: copy.copied
        onPenChanged: requestPaint()
        onDoneChanged: requestPaint()
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d");
            const s = Math.min(width, height);
            ctx.reset();
            ctx.strokeStyle = pen;
            ctx.lineWidth = Math.max(1.25, s / 14);
            ctx.lineJoin = "round";
            ctx.lineCap = "round";
            const u = s / 24;
            if (done) {
                ctx.beginPath();
                ctx.moveTo(6 * u, 12.5 * u);
                ctx.lineTo(10.5 * u, 17 * u);
                ctx.lineTo(18 * u, 7.5 * u);
                ctx.stroke();
                return;
            }
            // Two sheets: the back one shows only where the front one doesn't cover it.
            ctx.beginPath();
            ctx.moveTo(14.5 * u, 6 * u);
            ctx.lineTo(14.5 * u, 5 * u);
            ctx.arcTo(14.5 * u, 4 * u, 13.5 * u, 4 * u, u);
            ctx.lineTo(5 * u, 4 * u);
            ctx.arcTo(4 * u, 4 * u, 4 * u, 5 * u, u);
            ctx.lineTo(4 * u, 14.5 * u);
            ctx.arcTo(4 * u, 15.5 * u, 5 * u, 15.5 * u, u);
            ctx.lineTo(6 * u, 15.5 * u);
            ctx.stroke();
            ctx.beginPath();
            ctx.roundedRect(8.5 * u, 8.5 * u, 11.5 * u, 11.5 * u, 1.5 * u, 1.5 * u);
            ctx.stroke();
        }
    }

    TextEdit {
        id: clip
        visible: false
        textFormat: TextEdit.PlainText
    }
    Timer {
        id: tick
        interval: copy.tickFor
    }
}
