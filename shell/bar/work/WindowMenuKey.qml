import QtQuick
import Quickshell.Hyprland
import "../../input"
import "../../logic/work.js" as Work

// Alt+Space, or the switcher's Menu key: the focused window's menu, opened from the window list
// on the focused monitor's bar (the same menu a right-click on the window's tab shows).
QtObject {
    id: key

    required property var island

    property Connections conn: Connections {
        target: InputBus
        function onWindowMenu() {
            var root = key.island, m = Hyprland.focusedMonitor;
            if (!m || m.name !== root.monitorName || InputBus.switching)
                return;
            var f = Work.normAddr(root.focusedAddr || root.activeAddr());
            var w = root.windows.find(function (x) { return Work.normAddr(x.address) === f; });
            console.log("uq-input: window menu for " + (w ? w.title : "no window (" + f + ", " + root.windows.length + " listed)"));
            if (w && !Work.isHyprDialog(w.cls))
                root.openMenu(root, w);
        }
    }
}
