pragma ComponentBehavior: Bound
import QtQuick
import "../core"
import "../widgets"
import "../logic/appcontext.js" as C

// The right-click menu of an app in the app menu and look=see>do_ (Menu key or Shift+F10 on the
// keyboard): Open, the app's own actions ("New Private Window"), the actions other apps add for
// it (Phase 4 spec §2.4.2), then Add to / Remove from favourites and Uninstall…. Rows come from
// appcontext.js. Every choice is a bridge call (Launch, SetSetting, Uninstall); the shell never
// builds a command line. Uninstall… shows only for an app the bridge says can go (AppOwner): a
// package goes to bindaru, which asks before it removes anything; a Flatpak asks here first.
// Fills its parent while open, so a click outside closes it.
Item {
    id: menu

    property var registry: Widgets
    property var bridge: Bridge
    // id -> the app's desktop actions (Quickshell's DesktopEntry.actions); the parent sets it,
    // so this file needs no Quickshell import and loads in qmltestrunner.
    property var actionsOf: function (id) { return []; }
    property string appId: ""
    property var item: null
    property var owner: null
    // The Flatpak confirm step is showing.
    property bool confirming: false
    property int current: 0
    property bool open: false
    readonly property string appName: String(item && item.name ? item.name : appId)
    readonly property var rows: open
        ? C.rows(appId, desktopList, registry.actionsFor(appId), Settings.values.pinned || [],
                 Settings.loaded, owner)
        : []
    property var desktopList: []
    // Where the menu was opened from, for the parent's Open (look=see>do_'s {group, index}).
    property var openSlot: null

    // Open the app (the parent launches it, so its recents and errors stay its own).
    signal openRequested(var item)
    // Something was started: the launcher closes.
    signal done()
    // A choice failed; `text` says why, for the parent's error line.
    signal failed(string text)

    anchors.fill: parent
    visible: open
    z: 100

    // Open at (x, y) of `anchorItem` for `entry` (an app row: {id, name, ...}). False (and
    // nothing shown) when there is no app or the session is locked.
    function openAt(anchorItem, x, y, entry) {
        var id = entry ? String(entry.id || "") : "";
        if (id === "" || Bridge.locked) {
            close();
            return false;
        }
        appId = id;
        item = entry;
        owner = null;
        confirming = false;
        desktopList = C.desktopActions(actionsOf(id));
        current = 0;
        open = true;
        menu.bridge.call("AppOwner", [id]).then(function (o) {
            if (menu.open && menu.appId === id)
                menu.owner = o;
        }).catch(function (e) {
            console.warn("uq[LAUNCH-004] who installed " + id + " is unknown: " + e);
        });
        var p = anchorItem.mapToItem(menu, x, y);
        box.x = Math.max(0, Math.min(p.x, menu.width - box.width));
        box.y = Math.max(0, Math.min(p.y, menu.height - box.implicitHeight));
        box.forceActiveFocus();
        return true;
    }

    function close() {
        open = false;
        confirming = false;
        owner = null;
        desktopList = [];
        item = null;
        appId = "";
    }

    function choose(row) {
        if (!row || Bridge.locked)
            return;
        var id = appId, entry = item, name = appName;
        switch (row.kind) {
        case "open":
            close();
            openRequested(entry);
            return;
        case "integration":
            var ok = registry.runAction(row.action, id);
            close();
            if (ok)
                done();
            return;
        case "favourite":
            var pins = C.toggledFavourites(Settings.values.pinned || [], id, Settings.loaded);
            close();
            if (pins !== null)
                menu.bridge.call("SetSetting", ["pinned", pins]).catch(function (e) {
                    console.warn("uq[LAUNCH-004] favourites for " + id + ": " + e);
                    menu.failed("Couldn't change your favourites: " + e);
                });
            return;
        case "uninstall":
            if (row.flatpak && !confirming) {
                confirming = true;
                current = 0;
                return;
            }
            break;
        case "separator":
            return;
        }
        var c = C.call(row, id);
        close();
        if (c === null)
            return;
        // The launcher closes once an action has started or bindaru's window has taken over a
        // package. While a Flatpak goes it stays open (the app then leaves the list), and a
        // failure shows in its error line, as a failed launch does.
        menu.bridge.call(c.call, c.args).then(function (r) {
            if (row.kind !== "uninstall" || (r && r.handed_to))
                menu.done();
        }).catch(function (e) {
            console.warn("uq[LAUNCH-004] " + c.call + " " + id + " failed: " + e);
            menu.failed((row.kind === "uninstall" ? "Couldn't uninstall " : "Couldn't open ")
                        + name + ": " + e);
        });
    }

    // The rows the keyboard walks: the menu's, or the confirm step's two buttons.
    readonly property var keyRows: confirming
        ? [{ kind: "uninstall", text: "Uninstall", flatpak: true }, { kind: "cancel", text: "Cancel" }]
        : rows

    function activate(index) {
        var r = keyRows[index];
        if (!r)
            return;
        if (r.kind === "cancel")
            close();
        else
            choose(r);
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: menu.close()
    }

    Rectangle {
        id: box
        objectName: "appContextMenu"
        width: 240
        implicitHeight: (menu.confirming ? confirmCol.implicitHeight : col.implicitHeight) + Theme.gapIn * 2
        height: implicitHeight
        radius: Theme.radiusControl
        color: Theme.surface
        border.color: Theme.border
        border.width: Theme.borderWidth
        Accessible.role: Accessible.PopupMenu
        Accessible.name: "Menu for " + menu.appName
        Keys.onPressed: function (event) {
            if (event.key === Qt.Key_Escape) {
                if (menu.confirming)
                    menu.confirming = false;
                else
                    menu.close();
            } else if (event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
                menu.current = C.nextRow(menu.keyRows, menu.current, 1);
            } else if (event.key === Qt.Key_Up || event.key === Qt.Key_Backtab) {
                menu.current = C.nextRow(menu.keyRows, menu.current, -1);
            } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
                menu.activate(menu.current);
            } else {
                return;
            }
            event.accepted = true;
        }

        Column {
            id: col
            visible: !menu.confirming
            x: Theme.gapIn
            y: Theme.gapIn
            width: box.width - Theme.gapIn * 2

            Repeater {
                model: menu.confirming ? [] : menu.rows
                delegate: Item {
                    id: slot
                    required property var modelData
                    required property int index
                    readonly property bool sep: modelData.kind === "separator"
                    width: col.width
                    height: sep ? Theme.gapIn * 2 + 1 : 28

                    Rectangle {
                        visible: slot.sep
                        anchors.verticalCenter: parent.verticalCenter
                        x: Theme.gapIn
                        width: parent.width - Theme.gapIn * 2
                        height: 1
                        color: Theme.border
                    }
                    UqPick {
                        id: entry
                        visible: !slot.sep
                        anchors.fill: parent
                        hovered: entryMouse.containsMouse
                        focused: menu.current === slot.index && box.activeFocus && !entryMouse.containsMouse
                        objectName: "appContext-" + slot.modelData.kind
                        Accessible.role: Accessible.MenuItem
                        Accessible.name: String(slot.modelData.text)
                        Accessible.onPressAction: menu.choose(slot.modelData)

                        UqText {
                            anchors.fill: parent
                            anchors.leftMargin: Theme.gapIn * 2
                            anchors.rightMargin: Theme.gapIn
                            verticalAlignment: Text.AlignVCenter
                            elide: Text.ElideRight
                            text: String(slot.modelData.text)
                            font.bold: slot.modelData.kind === "open"
                            color: slot.modelData.kind === "uninstall" ? Theme.error : entry.ink
                        }
                        MouseArea {
                            id: entryMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onEntered: menu.current = slot.index
                            onClicked: menu.choose(slot.modelData)
                        }
                    }
                }
            }
        }

        // A Flatpak's "Uninstall…" asks once more, here, before anything is removed.
        Column {
            id: confirmCol
            visible: menu.confirming
            x: Theme.gapIn * 2
            y: Theme.gapIn
            width: box.width - Theme.gapIn * 4
            spacing: Theme.gapIn

            UqText {
                width: parent.width
                topPadding: Theme.gapIn
                wrapMode: Text.Wrap
                text: C.confirmText(menu.appName)
            }
            Row {
                spacing: Theme.gapIn
                layoutDirection: Qt.RightToLeft
                width: parent.width
                Repeater {
                    model: menu.confirming ? menu.keyRows : []
                    delegate: UqPick {
                        id: btn
                        required property var modelData
                        required property int index
                        width: 96
                        height: 28
                        rest: Theme.surfaceAlt
                        hovered: btnMouse.containsMouse
                        focused: menu.current === index && box.activeFocus && !btnMouse.containsMouse
                        objectName: "appContextConfirm-" + modelData.kind
                        Accessible.role: Accessible.Button
                        Accessible.name: String(modelData.text)
                        UqText {
                            anchors.centerIn: parent
                            text: String(btn.modelData.text)
                            color: btn.modelData.kind === "uninstall" ? Theme.error : btn.ink
                        }
                        MouseArea {
                            id: btnMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: menu.activate(btn.index)
                        }
                    }
                }
            }
        }
    }
}
