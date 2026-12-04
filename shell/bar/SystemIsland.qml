import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland
import Quickshell.Widgets
import "../core"
import "../services"
import "../logic/barparts.js" as Parts
import "../logic/dock.js" as Dock
import "../logic/minimise.js" as Min
import "../logic/quick.js" as Q
import "../logic/quickui.js" as U
import "islands"

// App-menu button, workspaces, and the pinned apps that aren't open (open ones are pills on the
// Open windows island).
Island {
    id: root
    property var screen: null
    readonly property real dpr: screen ? screen.devicePixelRatio : 1
    readonly property int iconSize: 22
    readonly property int cell: 28

    // "<id>" or "name:<name>" -> layout name
    property var layouts: ({})
    property var dockModel: []
    property var menuEntry: null
    // Not the title events: Quickshell sets each title from them, and the title watcher below
    // rebuilds the dock.
    readonly property var refreshEvents: ["openwindow", "closewindow", "movewindowv2",
        "changefloatingmode", "workspacev2"]

    // Sizes: Icon is the app menu button; Small adds the focused workspace; Medium as many
    // workspaces as fit (the focused one always among them); Large adds each workspace's layout
    // and, in what is left, the pinned apps that aren't open.
    // What its settings leave out (shell.bar.options.system; the app menu button always shows).
    readonly property var opts: BarLayout.options.system || ({})
    readonly property bool showWorkspaces: Parts.on(opts, "workspaces")
    readonly property bool showDock: Parts.on(opts, "dock")
    readonly property real menuW: Math.min(cell, room)
    readonly property real wsW: size === "large" ? cell + Theme.fontSize : cell
    readonly property real wsRoom: room - menuW - Theme.gapIn
    readonly property var wsShown: {
        var all = sortedWorkspaces();
        if (isIcon || !showWorkspaces)
            return [];
        var cap = size === "small" ? 1 : Math.max(1, Math.floor((wsRoom + Theme.gapIn) / (wsW + Theme.gapIn)));
        var focusedWs = null;
        for (var i = 0; i < all.length; i++)
            if (all[i].focused)
                focusedWs = all[i];
        if (size === "small")
            return focusedWs ? [focusedWs] : all.slice(0, 1);
        var out = all.slice(0, cap);
        if (focusedWs !== null && out.indexOf(focusedWs) < 0 && out.length > 0)
            out[out.length - 1] = focusedWs;
        return out;
    }
    readonly property int dockRoomCount: {
        if (size !== "large" || !showDock)
            return 0;
        var used = wsShown.length * (wsW + Theme.gapIn) + 1 + Theme.gapIn;
        return Math.max(0, Math.floor((wsRoom - used) / (cell + Theme.gapIn)));
    }
    // Pinned apps with no window open: an open app has its windows on the Open windows island,
    // and comes back here when its last window closes.
    readonly property var dockShown: Dock.launchers(dockModel).slice(0, dockRoomCount)

    // --- helpers ---
    function hexAddr(a) {
        var s = String(a);
        return s.indexOf("0x") === 0 ? s : "0x" + s;
    }
    function layoutFor(ws) {
        return U.workspaceLayout(layouts, ws, U.defaultLayout(Settings.values));
    }
    function layoutGlyph(l) {
        return Q.layoutGlyph(l);
    }
    function sortedWorkspaces() {
        var out = [];
        var vals = Hyprland.workspaces.values;
        for (var i = 0; i < vals.length; i++)
            if (vals[i].id > 0)
                out.push(vals[i]);
        out.sort(function (a, b) { return a.id - b.id; });
        return out;
    }
    // Looked up once per class (each dock rebuild asks for every window): emptied when the
    // installed apps change.
    property var idCache: ({})
    function lookupId(cls) {
        if (cls in idCache)
            return idCache[cls];
        var d = DesktopEntries.heuristicLookup(cls);
        var id = d ? d.id : null;
        idCache[cls] = id;
        return id;
    }
    Connections {
        target: DesktopEntries.applications
        function onValuesChanged() { root.idCache = {}; root.rebuildDock(); }
    }
    function rebuildDock() {
        var tls = [], vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++) {
            var t = vals[i], o = t.lastIpcObject || ({});
            tls.push({
                address: hexAddr(t.address),
                cls: o["class"] ? String(o["class"]) : "",
                title: t.title,
                workspace: t.workspace ? t.workspace.name : "",
                minimised: t.workspace ? t.workspace.name === "special:minimized" : false,
                monitor: t.monitor ? t.monitor.name : ""
            });
        }
        var es = Dock.entries(Settings.values.pinned || [], tls, lookupId);
        es.forEach(function (e) {
            var d = e.id.indexOf("class:") === 0 ? null : DesktopEntries.byId(e.id);
            e.icon = d && d.icon ? d.icon : (e.id.indexOf("class:") === 0 ? e.id.substring(6).toLowerCase() : e.id);
        });
        // Unchanged (most refreshes): keep the model, so the dock's delegates aren't rebuilt.
        var key = JSON.stringify(es);
        if (key !== dockKey) {
            dockKey = key;
            dockModel = es;
        }
    }
    property string dockKey: ""
    function refreshLayouts() {
        Bridge.call("GetLayouts", []).then(function (m) {
            // The island may be gone by now (the bar rebuilds its islands when they move).
            if (root && m && typeof m === "object")
                root.layouts = m;
        }).catch(function () {});
    }
    function toplevelFor(address) {
        var vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++)
            if (hexAddr(vals[i].address) === address)
                return vals[i];
        return null;
    }
    function activate(entry) {
        if (!entry.running) {
            var lid = Dock.launchId(entry);
            if (lid !== null)
                Bridge.call("Launch", [{ desktop_id: lid }]);
        } else if (entry.minimisedOnly) {
            var addr = entry.windows[0];
            var t = toplevelFor(addr);
            var ws = t && t.lastIpcObject ? Min.wsFromTags(t.lastIpcObject.tags) : null;
            if (ws === null)
                ws = Hyprland.focusedWorkspace ? Hyprland.focusedWorkspace.id : 1;
            Bridge.call("Dispatch", ["restore", { address: addr, to_ws: ws }]);
        } else {
            var cur = Hyprland.activeToplevel ? [hexAddr(Hyprland.activeToplevel.address)] : [];
            var next = Dock.nextWindow(entry, cur);
            if (next)
                Bridge.call("Dispatch", ["focus_window", { address: next }]);
        }
    }
    function togglePin(entry) {
        var pins = Dock.togglePin(Settings.values.pinned || [], entry.id, Settings.loaded);
        if (pins !== null)
            Bridge.call("SetSetting", ["pinned", pins]);
    }

    Component.onCompleted: { rebuildDock(); refreshLayouts(); }

    // Events only request a refresh; the reply arrives asynchronously and shows up as
    // lastIpcObjectChanged on the toplevels, which is what triggers the rebuild.
    Timer {
        id: debounce
        interval: 60
        onTriggered: root.rebuildDock()
    }
    // Focus moved. Not the activewindowv2 event: Hyprland sends that again, for the same window,
    // on every title change of the focused window.
    Connections {
        target: Hyprland
        function onActiveToplevelChanged() { HyprRefresh.request(); }
    }
    Connections {
        target: Hyprland
        function onRawEvent(event) {
            if (root.refreshEvents.indexOf(event.name) >= 0)
                HyprRefresh.request();
        }
    }
    Connections {
        target: Hyprland.toplevels
        function onValuesChanged() { debounce.restart(); }
    }
    // One watcher per toplevel: refreshed class/tags/title/workspace rebuild the dock.
    Instantiator {
        model: Hyprland.toplevels.values
        delegate: QtObject {
            required property var modelData
            property Connections watch: Connections {
                target: modelData
                function onLastIpcObjectChanged() { debounce.restart(); }
                function onTitleChanged() { debounce.restart(); }
                function onWorkspaceChanged() { debounce.restart(); }
            }
        }
    }
    Connections {
        target: Settings
        function onValuesChanged() { debounce.restart(); }
    }
    Connections {
        target: Bridge
        function onConnectedChanged() { if (Bridge.connected) root.refreshLayouts(); }
        function onLayoutChanged(ws, layout) {
            var m = Object.assign({}, root.layouts);
            m[ws] = layout;
            root.layouts = m;
        }
    }

    RowLayout {
        id: row
        anchors.verticalCenter: parent.verticalCenter
        anchors.left: parent.left
        spacing: Theme.gapIn

        // App menu: opens AppMenu under this button, on this island's screen.
        Rectangle {
            id: menuButton
            // Read by AppMenu: its focus grab includes this bar so a second click toggles it shut.
            readonly property var barWindow: root.QsWindow.window
            readonly property bool open: Surfaces.open === "appmenu" && Surfaces.anchor === menuButton
            Layout.preferredWidth: root.menuW
            Layout.preferredHeight: root.cell
            radius: Theme.radiusControl
            color: open ? Theme.accent : (menuMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt)
            Behavior on color { ColorAnimation { duration: Motion.fast } }
            Accessible.role: Accessible.Button
            Accessible.name: "App menu"
            UqText {
                anchors.centerIn: parent
                text: "☰"
                color: menuButton.open ? Theme.accentText : Theme.textMuted
            }
            MouseArea {
                id: menuMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: Surfaces.toggle("appmenu", root.screen, menuButton)
            }
        }

        Repeater {
            model: root.wsShown
            delegate: Rectangle {
                required property var modelData
                Layout.preferredWidth: root.wsW
                Layout.preferredHeight: root.cell
                radius: Theme.radiusControl
                color: modelData.focused ? Theme.accent : (wsMouse.containsMouse ? Theme.surfaceAlt : "transparent")
                Behavior on color { ColorAnimation { duration: Motion.fast } }
                Row {
                    id: wsRow
                    anchors.centerIn: parent
                    spacing: 3
                    UqText {
                        text: String(modelData.id)
                        color: modelData.focused ? Theme.accentText : Theme.text
                    }
                    UqText {
                        visible: root.size === "large"
                        text: root.layoutGlyph(root.layoutFor(modelData))
                        color: modelData.focused ? Theme.accentText : Theme.textMuted
                    }
                }
                MouseArea {
                    id: wsMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: Bridge.call("Dispatch", ["focus_workspace", { id: modelData.id }])
                }
            }
        }

        Rectangle {
            Layout.preferredWidth: 1
            Layout.preferredHeight: root.cell * 0.6
            color: Theme.border
            visible: root.dockShown.length > 0
        }

        Repeater {
            model: root.dockShown
            delegate: Item {
                id: dockItem
                required property var modelData
                Layout.preferredWidth: root.cell
                Layout.preferredHeight: root.cell

                Rectangle {
                    anchors.fill: parent
                    radius: Theme.radiusControl
                    color: dockMouse.containsMouse ? Theme.surfaceAlt : "transparent"
                    Behavior on color { ColorAnimation { duration: Motion.fast } }
                }
                IconImage {
                    anchors.centerIn: parent
                    width: root.iconSize
                    height: root.iconSize
                    implicitSize: root.iconSize
                    backer.sourceSize.width: root.iconSize * root.dpr
                    backer.sourceSize.height: root.iconSize * root.dpr
                    opacity: dockItem.modelData.minimisedOnly ? 0.5 : 1
                    source: Quickshell.iconPath(dockItem.modelData.icon, true)
                        || Quickshell.iconPath("application-x-executable", true)
                }
                // running indicator
                Rectangle {
                    visible: dockItem.modelData.running
                    width: 10; height: 2; radius: 1
                    color: Theme.accent
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                }
                MouseArea {
                    id: dockMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: function (mouse) {
                        if (mouse.button === Qt.RightButton) {
                            // Nothing to pin: the right click is the island's own.
                            if (!Dock.canPin(dockItem.modelData) || !Settings.loaded) {
                                root.menuRequested(dockItem);
                                return;
                            }
                            if (menu.open && menu.anchorItem === dockItem) {
                                menu.hide();
                                return;
                            }
                            root.menuEntry = dockItem.modelData;
                            menu.show(dockItem, pinMenu);
                        } else {
                            root.activate(dockItem.modelData);
                        }
                    }
                }
            }
        }
    }

    // Pin or unpin, under the dock icon: an island popup, so it has the keyboard (Enter, Esc) and
    // replaces any other bar popup.
    LazyPopup {
        id: menu
    }
    Component {
        id: pinMenu
        Column {
            width: Theme.fontSize * 12
            spacing: 2
            MenuRow {
                width: parent.width
                text: root.menuEntry && root.menuEntry.pinned ? "Unpin" : "Pin"
                onActivated: {
                    var entry = root.menuEntry;
                    menu.hide();
                    root.togglePin(entry);
                }
                Component.onCompleted: forceActiveFocus()
            }
            // The island's own menu, which this right click stood in for.
            MenuRow {
                objectName: "dockIslandMenu"
                width: parent.width
                text: "uQ Island Menu…"
                onActivated: {
                    var anchor = menu.anchorItem;
                    menu.hide();
                    root.menuRequested(anchor);
                }
            }
        }
    }
}
