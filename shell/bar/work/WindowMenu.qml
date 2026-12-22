// The window's menu: minimise, full or half width, float, pin, the app's own actions, move, close,
// end task, and the Island Menu.
import QtQuick
import QtQuick.Effects
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland
import Quickshell.Widgets
import "../../core"
import "../../services"
import "../../notif"
import "../../osk"
import "../islands"
import "../../logic/minimise.js" as Min
import "../../logic/work.js" as Work
import "../../logic/dock.js" as Dock
import "../../logic/appcontext.js" as AppContext

ColumnLayout {
    id: mcol
    // Passed in from WorkIsland.qml.
    property var menuPopup
    property var root

    spacing: 2
    width: Theme.fontSize * 20
    // Null, never undefined: the rows test for null, also while the menu is being taken down.
    readonly property var w: root ? (root.menuWindow || null) : null
    readonly property var tl: w ? root.toplevelFor(w.address) : null
    readonly property var ipc: tl && tl.lastIpcObject ? tl.lastIpcObject : ({})
    readonly property var app: w ? root.appOf(w.cls) : null
    // The app's own actions ("New Private Window"), from its desktop entry.
    readonly property var actions: {
        var d = app && app.id !== "" ? DesktopEntries.byId(app.id) : null;
        return d ? AppContext.desktopActions(d.actions) : [];
    }
    function done() { menuPopup.hide(); }

    UqText {
        text: mcol.w ? (mcol.w.title || mcol.w.cls) : ""
        baseBold: true
        Layout.fillWidth: true
    }
    MenuRow {
        id: firstRow
        Layout.fillWidth: true
        text: mcol.w && mcol.w.minimised ? "Restore" : "Minimise"
        onActivated: {
            if (mcol.w.minimised)
                root.choose(mcol.w);
            else
                root.act(mcol.w, "minimise");
            mcol.done();
        }
        Component.onCompleted: forceActiveFocus()
    }
    MenuRow {
        visible: mcol.w !== null && !mcol.w.minimised
        Layout.fillWidth: true
        text: mcol.w && root.isFull(mcol.w) ? "Half width" : "Full width"
        onActivated: { root.setFull(mcol.w, !root.isFull(mcol.w)); mcol.done(); }
    }
    MenuRow {
        visible: mcol.w !== null && !mcol.w.minimised
        Layout.fillWidth: true
        text: mcol.ipc["floating"] === true ? "Tile" : "Float"
        onActivated: { root.act(mcol.w, "toggle_float"); mcol.done(); }
    }
    // The arrange key mode (SUPER+R): the arrows move the window, Tab switches to resizing. Its
    // card has buttons for the same keys, so the mouse alone can do it too.
    MenuRow {
        visible: mcol.w !== null && !mcol.w.minimised
        Layout.fillWidth: true
        text: "Move or resize with the arrow keys"
        onActivated: {
            var addr = mcol.w.address;
            mcol.done();
            Bridge.call("Dispatch", ["focus_window", { address: addr, keep_pointer: true }])
                .then(function () { PadLink.send({ cmd: "arrange" }); })
                .catch(function (e) { console.warn("uq[WIN-001] arrange a window: " + e); });
        }
    }
    MenuRow {
        visible: mcol.w !== null && Dock.canPin({ id: root.appOf(mcol.w.cls).id || "class:" })
            && root.appOf(mcol.w.cls).id !== ""
        Layout.fillWidth: true
        text: mcol.w && root.isPinned(mcol.w) ? "Unpin the app" : "Pin the app"
        onActivated: { root.togglePin(mcol.w); mcol.done(); }
    }
    Repeater {
        model: mcol.actions
        delegate: MenuRow {
            required property var modelData
            Layout.fillWidth: true
            text: modelData.name
            onActivated: {
                var c = AppContext.call({ kind: "desktop", action: modelData.id }, mcol.app.id);
                mcol.done();
                Bridge.call(c.call, c.args)
                    .catch(function (e) { console.warn("uq[LAUNCH-001] an app's own action: " + e); });
            }
        }
    }
    UqText {
        visible: mcol.w !== null && !mcol.w.minimised
        text: "Move to workspace"
        color: Theme.textMuted
    }
    Flow {
        visible: mcol.w !== null && !mcol.w.minimised
        Layout.fillWidth: true
        spacing: 2
        Repeater {
            model: Work.wsChoices()
            delegate: MenuRow {
                required property int modelData
                text: String(modelData)
                Accessible.name: "Move to workspace " + modelData
                onActivated: { root.act(mcol.w, "move", { workspace: modelData }); mcol.done(); }
            }
        }
    }
    MenuRow {
        Layout.fillWidth: true
        text: "Close"
        detail: "Middle click"
        onActivated: { root.act(mcol.w, "close"); mcol.done(); }
    }
    EndTask {
        Layout.fillWidth: true
        appName: mcol.app && mcol.app.name ? mcol.app.name : "the app"
        onConfirmed: { root.act(mcol.w, "end_task"); mcol.done(); }
    }
    MenuRow {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        text: "uQ Island Menu…"
        onActivated: {
            mcol.done();
            root.menuRequested(root);
        }
    }
}
