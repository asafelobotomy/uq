import QtQuick

// Drag an icon of another app sideways to give it another place (logic/trayorder.js). Put it in
// the icon itself (a handler of the item, not an item laid over it, so clicks still reach the
// icon's own MouseArea); it takes over once the pointer has moved a little. The icon follows the
// pointer (`shift`, for its transform); on release `dropped(dx)` says how far it went. Off in the
// bar's edit mode, where the islands themselves are dragged.
DragHandler {
    id: grip

    property bool allowed: true
    readonly property bool dragging: active
    readonly property real shift: active ? activeTranslation.x : 0
    property real lastDx: 0
    signal dropped(real dx)

    target: null
    yAxis.enabled: false
    enabled: allowed && !BarLayout.editing
    cursorShape: active ? Qt.ClosedHandCursor : Qt.ArrowCursor
    onActiveTranslationChanged: if (active) lastDx = activeTranslation.x
    onActiveChanged: {
        if (active)
            lastDx = 0;
        else
            dropped(lastDx);
    }
}
