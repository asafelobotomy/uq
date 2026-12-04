import QtQuick
import "../../core"

// A list that scrolls when it is taller than its room: the wheel (or a drag) moves it, a thin
// bar on the right says there is more and where, and the row the keyboard is on is always
// brought into view. Children go inside; `contentHeight` is theirs to bind.
Flickable {
    id: flick

    clip: true
    contentWidth: width
    boundsBehavior: Flickable.StopAtBounds
    readonly property bool scrolls: contentHeight > height + 1

    // Bring `item` (somewhere inside) into view, with a little air around it.
    function reveal(item) {
        if (!item || !scrolls)
            return;
        for (var p = item.parent; p && p !== contentItem; p = p.parent) {}
        if (!p)
            return;
        var top = item.mapToItem(contentItem, 0, 0).y, pad = Theme.gapIn;
        if (top - pad < contentY)
            contentY = Math.max(0, top - pad);
        else if (top + item.height + pad > contentY + height)
            contentY = Math.min(contentHeight - height, top + item.height + pad - height);
    }

    readonly property Item focusItem: Window.activeFocusItem
    onFocusItemChanged: reveal(focusItem)
    // Content that got shorter must not leave the view past its end.
    onContentHeightChanged: if (contentY > Math.max(0, contentHeight - height)) contentY = Math.max(0, contentHeight - height)

    Rectangle {
        objectName: "scrollMark"
        parent: flick
        visible: flick.scrolls
        anchors.right: parent.right
        width: 3
        radius: 1.5
        color: Theme.textMuted
        opacity: 0.6
        y: flick.height * (flick.contentY / flick.contentHeight)
        height: Math.max(Theme.fontSize, flick.height * (flick.height / flick.contentHeight))
    }
}
