import QtQuick

// The one look for a choice in a menu, list, tab row or picker, everywhere in the shell.
// `selected`: the current choice, a solid fill with a frame. `hovered` or `focused`: the same
// fill and frame seen through, the frame at full strength for the keyboard. Text and icons on
// it take `ink`. The apps' copy is native/uq-consts/UqPick.qml; uq-core's native_consts test
// holds the two together.
Rectangle {
    id: pick

    property bool selected: false
    property bool hovered: false
    // The keyboard is on it. Defaults to this item's own focus; bind it to the row's when
    // this is a background.
    property bool focused: activeFocus
    // false: a row that can't be chosen never lights up.
    property bool usable: true
    // The colour at rest: none for a menu row, a surface for a chip or button.
    property color rest: "transparent"
    // false: no fade (a row whose focus changes while its window is hidden).
    property bool fade: true
    readonly property bool underCursor: usable && (hovered || focused)
    // The keyboard is on it and nothing else lights it: it gets the hover's wash, unfaded.
    readonly property bool keyWash: usable && focused && !hovered && !selected
    // The colour for text and icons on this row.
    readonly property color ink: selected ? Theme.selectText : Theme.text
    // And for the quieter text beside it (a detail, a second line).
    readonly property color inkMuted: selected ? Theme.seeThrough(Theme.selectText, 0.75) : Theme.textMuted

    radius: Theme.radiusControl
    // The fill fades with the pointer and the choice. The keyboard's share (the frame and
    // the wash below) snaps: focus moves while popups are hidden, and a fade there costs frames.
    color: selected ? Theme.selectFill
        : (usable && hovered ? (rest.a > 0 ? Qt.tint(rest, Theme.hoverFill) : Theme.hoverFill) : rest)
    border.color: selected ? (underCursor ? Theme.text : Theme.selectFrame)
        : (focused ? Theme.accent : Theme.hoverFrame)
    border.width: selected || underCursor
        ? (focused && usable ? Math.max(2, Theme.selectFrameWidth) : Theme.selectFrameWidth) : 0
    Behavior on color {
        enabled: pick.fade
        ColorAnimation { duration: Motion.fast }
    }
    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        visible: pick.keyWash
        color: Theme.hoverFill
    }
}
