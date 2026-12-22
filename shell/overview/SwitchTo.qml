pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland
import "../core"
import "../input"

// Goes to the window or workspace picked in the switcher or the overview. It waits for that layer
// to be gone, so Hyprland's own refocus as the layer goes comes first and the pick has the last
// word.
Singleton {
    id: root

    property var pending: null
    property bool pendingMenu: false

    // `w` as from WindowList.read(); `thenMenu` opens the window's menu once it is there.
    function window(w, thenMenu) {
        if (!w)
            return;
        root.pendingMenu = thenMenu === true;
        root.pending = w.minimised
            ? ["restore", { address: w.address, to_ws: Hyprland.focusedWorkspace ? Hyprland.focusedWorkspace.id : 1 }]
            : ["focus_window", { address: w.address, keep_pointer: true }];
        soon.restart();
    }
    function workspace(id) {
        root.pendingMenu = false;
        root.pending = ["focus_workspace", { id: id }];
        soon.restart();
    }

    Timer {
        id: soon
        interval: 80
        onTriggered: {
            var call = root.pending, thenMenu = root.pendingMenu;
            root.pending = null;
            if (!call)
                return;
            Bridge.call("Dispatch", call).then(function () {
                if (thenMenu)
                    menuSoon.restart();
            }).catch(function (e) { console.warn("uq[WIN-001] switch to a window: " + e); });
        }
    }
    Timer {
        id: menuSoon
        interval: 120
        onTriggered: InputBus.windowMenu()
    }
}
