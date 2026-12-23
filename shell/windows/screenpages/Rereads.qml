pragma ComponentBehavior: Bound
// When the screen pages read Hyprland's lists: after a change, twice more when windows are still being placed, and never from lists older than an arrange.
import QtQuick
import "../../services"

QtObject {
    id: root

    // Lists asked for here are in, and show the windows as they are now.
    signal fresh()

    // Set when this asked for fresh lists, so the settle after it looks.
    property bool asked: false
    // windowsOnly: a focus change, which moves no screen and changes no layout, needs only the
    // window list (as ColumnPolicy does); everything else reads the screens and workspaces too.
    function refresh(windowsOnly) {
        root.asked = true;
        HyprRefresh.request(windowsOnly === true ? null : { monitors: true, workspaces: true });
    }
    // After a change that moves windows, Hyprland goes on placing them for a while with no event
    // of its own: a window made Full (fullscreen 1) is reported at once, but the columns beside
    // it reach their new places only a few hundred ms later. The pages and the edge strips would
    // keep the places from the first read, so they are read again twice more.
    function refreshMoved(windowsOnly) {
        root.refresh(windowsOnly);
        root.lateReads = 2;
        lateRead.restart();
    }
    property int lateReads: 0
    property Timer lateRead: Timer {
        interval: 350
        onTriggered: {
            root.refresh(true);
            if (--root.lateReads > 0)
                lateRead.restart();
        }
    }

    // Arranges under way (hold, release), and the last lists asked for before one was done. Those
    // lists can show the windows as they were before it (a window let go of still stacked where
    // Hyprland put it), while the pages' starts already are as they will be: a read would carry
    // the old places over into them, and the pair just made would fall apart into two pages, one
    // of them off the screen. So `fresh` waits for lists asked for after it.
    property int arranging: 0
    property int staleSends: 0
    readonly property bool stale: root.arranging > 0 || HyprRefresh.settledSends <= root.staleSends
    function hold() { root.arranging++; }
    // The caller asks for fresh lists next.
    function release() {
        root.arranging--;
        root.staleSends = HyprRefresh.sends;
    }

    property Connections settles: Connections {
        target: HyprRefresh
        function onSettled() {
            if (!root.asked || root.stale)
                return;
            root.asked = false;
            root.fresh();
        }
    }
}
