import QtQuick
import "../core"
import "islands"

// An island's settings in a popup under the island, in edit mode (a left click on an island, or
// Enter on the selected one). The settings themselves are IslandForm; on a screen too short for
// them all they scroll.
IslandPopup {
    id: pop

    // {zone, index, id, size}: size is what the bar draws now (it may be smaller than chosen).
    property alias target: form.target
    // The room under the bar, less the edit panel's share at the bottom of the screen.
    readonly property real room: (screen ? screen.height : 720) - barBottom - Theme.gapIn - Theme.gapOut * 3 - Theme.fontSize * 10

    function showFor(slot, t) {
        form.setTarget(t);
        flick.contentY = 0;
        show(slot);
    }

    FollowFlick {
        id: flick
        objectName: "islandSettingsFlick"
        width: form.implicitWidth + (scrolls ? Theme.gapIn : 0)
        height: Math.max(Theme.fontSize * 8, Math.min(form.implicitHeight, pop.room))
        contentHeight: form.implicitHeight

        IslandForm {
            id: form
            anchorItem: pop.anchorItem
            onDismissed: pop.hide()
            onMoved: pop.hide()
        }
    }
}
