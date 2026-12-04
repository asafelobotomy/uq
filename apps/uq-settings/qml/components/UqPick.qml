// The one look for a choice in a menu, list or picker, the same as the shell's and the apps'
// (shell/core/UqPick.qml; uq-consts' [select] holds the numbers). `selected`: the current choice,
// a solid fill with a frame. `hovered` or `focused`: the same fill and frame seen through, the
// frame at full strength for the keyboard. Use it as a delegate's `background:`; a UqLabel on a
// selected row takes `highlighted: true`.
import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: pick

    property bool selected: false
    property bool hovered: false
    property bool focused: false
    readonly property bool underCursor: hovered || focused
    readonly property color fill: Kirigami.Theme.highlightColor
    readonly property color frame: Qt.rgba(fill.r + (Kirigami.Theme.textColor.r - fill.r) * 0.4,
        fill.g + (Kirigami.Theme.textColor.g - fill.g) * 0.4,
        fill.b + (Kirigami.Theme.textColor.b - fill.b) * 0.4, 1)

    radius: Math.max(0, Kirigami.Units.cornerRadius - 2)
    color: selected ? fill : (underCursor ? Qt.rgba(fill.r, fill.g, fill.b, 0.22) : "transparent")
    border.color: selected ? (underCursor ? Kirigami.Theme.textColor : frame)
        : (focused ? fill : Qt.rgba(frame.r, frame.g, frame.b, 0.55))
    border.width: selected || underCursor ? (focused ? 2 : 1) : 0
    Behavior on color {
        ColorAnimation { duration: Kirigami.Units.shortDuration }
    }
}
