import QtQuick

// A slim bar down the right edge of a Flickable while its content is taller than it is, sized
// and placed by how far it has scrolled, so a list that runs on below the edge says so. Put it
// inside the Flickable's parent with `flick` set; it takes no input. `reveal(item)` scrolls just
// far enough to show an item inside the Flickable (the one the keyboard moved to).
Rectangle {
    id: hint

    required property Flickable flick
    readonly property bool needed: flick.contentHeight > flick.height + 1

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
    x: flick.x + flick.width - width + Theme.gapIn
    y: flick.y + (flick.height - height) * (flick.contentY / Math.max(1, flick.contentHeight - flick.height))
    width: 3
    height: Math.max(24, flick.height * flick.height / Math.max(1, flick.contentHeight))
    radius: 1.5
    color: Theme.textMuted
    opacity: 0.6
}
