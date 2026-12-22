import QtQuick

// The shell's scroll bar: a slim handle down the right edge of a Flickable while its content is
// taller than it is, sized and placed by how far it has scrolled, so a list that runs on below
// the edge says so. It drags. Its width, and whether it hides while nothing scrolls, are the
// user's (Settings > Look and layouts > Scroll bars, through Theme). Put it inside the Flickable's
// parent, or in the Flickable itself with `parent: flick`, with `flick` set. `reveal(item)`
// scrolls just far enough to show an item inside the Flickable (the one the keyboard moved to).
Rectangle {
    id: hint

    required property Flickable flick
    readonly property bool needed: flick.contentHeight > flick.height + 1
    readonly property bool inside: parent === flick
    readonly property real travel: Math.max(1, flick.contentHeight - flick.height)
    /// The room a list inside keeps free on the right while the bar shows.
    readonly property int room: needed ? width + 4 : 0
    readonly property bool shown: !Theme.scrollAutoHide || recent.running || grab.containsMouse || grab.pressed

    function reveal(item) {
        if (!item || !needed)
            return;
        // Only items inside the scrolling content.
        for (var p = item; p && p !== flick.contentItem; p = p.parent)
            if (!p.parent)
                return;
        var top = item.mapToItem(flick.contentItem, 0, 0).y;
        var bottom = top + item.height;
        if (top < flick.contentY)
            flick.contentY = Math.max(0, top);
        else if (bottom > flick.contentY + flick.height)
            flick.contentY = Math.min(flick.contentHeight - flick.height, bottom - flick.height);
    }

    visible: needed
    x: inside ? flick.width - width : flick.x + flick.width - width + Theme.gapIn
    y: (inside ? 0 : flick.y) + (flick.height - height) * Math.max(0, Math.min(1, (flick.contentY - flick.originY) / travel))
    z: 1
    width: Theme.scrollSize
    height: Math.max(24, flick.height * flick.height / Math.max(1, flick.contentHeight))
    radius: width / 2
    color: grab.pressed ? Theme.accent : Theme.mix(Theme.surface, Theme.text, grab.containsMouse ? 0.65 : 0.45)
    opacity: shown ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Motion.slow } }

    Connections {
        target: hint.flick
        function onContentYChanged() {
            if (Theme.scrollAutoHide)
                recent.restart();
        }
    }
    Timer {
        id: recent
        interval: 1000
    }

    MouseArea {
        id: grab
        // Easier to hit than it is wide.
        anchors.fill: parent
        anchors.leftMargin: -3
        anchors.rightMargin: -3
        hoverEnabled: true
        preventStealing: true
        property real held: 0
        onPressed: mouse => held = mouse.y
        onPositionChanged: mouse => {
            if (!pressed)
                return;
            var top = grab.mapToItem(hint.flick, 0, mouse.y - held).y;
            var part = Math.max(0, Math.min(1, top / Math.max(1, hint.flick.height - hint.height)));
            hint.flick.contentY = hint.flick.originY + part * hint.travel;
        }
    }
}
