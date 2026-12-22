pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland
import "../logic/work.js" as Work

// Every window as a plain object, for the switcher and the overview, and what they need to draw
// one: its app's icon and its toplevel (for WindowShot).
Singleton {
    id: root

    function iconFor(cls) {
        var d = cls ? DesktopEntries.heuristicLookup(cls) : null;
        var name = d && d.icon ? d.icon : (cls ? cls.toLowerCase() : "");
        return (name && Quickshell.iconPath(name, true)) || Quickshell.iconPath("application-x-executable", true);
    }

    function read() {
        return Hyprland.toplevels.values.map(function (t) {
            var o = t.lastIpcObject || ({}), at = o.at || [0, 0], size = o.size || [0, 0];
            var wsName = t.workspace ? String(t.workspace.name) : "";
            var cls = o["class"] ? String(o["class"]) : "";
            return {
                address: Work.normAddr(t.address),
                title: t.title || "",
                cls: cls,
                ws: t.workspace ? t.workspace.id : 0,
                wsName: wsName,
                x: at[0], y: at[1], w: size[0], h: size[1],
                history: typeof o.focusHistoryID === "number" ? o.focusHistoryID : -1,
                minimised: wsName === "special:minimized",
                icon: root.iconFor(cls)
            };
        });
    }

    function toplevel(address) {
        var vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++)
            if (Work.normAddr(vals[i].address) === address)
                return vals[i];
        return null;
    }

    function screenFor(monitor) {
        var list = Quickshell.screens;
        for (var i = 0; monitor && i < list.length; i++)
            if (list[i].name === monitor.name)
                return list[i];
        return list.length > 0 ? list[0] : null;
    }
}
