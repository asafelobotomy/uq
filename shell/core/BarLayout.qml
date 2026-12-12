pragma Singleton
import QtQuick
import "../logic/barlayout.js" as L
import "../logic/barparts.js" as Parts

// The bar's layout as uqd has it (`shell.bar`, from Settings), edit mode, and the edits the bar
// makes: each sends the whole new layout with SetBarLayout; uqd validates it, saves it, and every
// bar redraws from the SettingsChanged that follows. Pure QML: loads under qmltestrunner.
QtObject {
    id: root

    // Settings.values; tests set their own.
    property var values: Settings.values
    readonly property var layout: L.layout(values)
    readonly property var options: layout.options || ({})
    // The last refusal from uqd, for the bar to show; "" when the last edit went through.
    property string error: ""
    // The bar popup that is open (IslandPopup); opening another closes it.
    property var activePopup: null

    // Sizes: the Icon size is a square island as tall as the bar; the other sizes are multiples
    // of it (barlayout.js UNITS), laid on a grid of columns about this wide that spans each
    // screen's bar exactly (barlayout.js grid). Islands are as far apart as windows are
    // (WindowLook.windowGap), so the bar fits together with the windows below it.
    readonly property int unit: 36
    readonly property var metrics: ({ unit: unit, gap: WindowLook.windowGap })

    // --- edit mode ---
    // While on, islands can be dragged, resized and set up; their own clicks are off. Every
    // screen's bar shows it; the bar on `editScreen` (a screen name) holds the keyboard.
    property bool editing: false
    property string editScreen: ""
    // The island the keyboard acts on in edit mode, as "zone:index"; "" for none.
    property string selected: ""
    // The Bar editor dialog (BarEditor.qml) is open: it opens with edit mode and Esc closes it
    // (edit mode goes on); while it is open it holds the keyboard and the screen is dimmed.
    property bool editorOpen: false

    function startEdit(screenName) {
        if (Bridge.locked)
            return;
        editScreen = screenName || "";
        selected = "";
        // The dialog first: the edit panel maps with edit mode and must not ask for the
        // keyboard then, or Esc would reach it (and finish editing) instead of the dialog.
        editorOpen = true;
        editing = true;
        if (activePopup)
            activePopup.hide();
    }
    function stopEdit() {
        editing = false;
        editorOpen = false;
        selected = "";
        if (activePopup)
            activePopup.hide();
    }
    function toggleEdit(screenName) {
        if (editing)
            stopEdit();
        else
            startEdit(screenName);
    }

    property Connections lockWatch: Connections {
        target: Bridge
        function onLockedChanged() {
            if (Bridge.locked)
                root.stopEdit();
        }
    }

    function placed(id) {
        return L.placed(layout, id);
    }

    // --- undo ---
    // The layouts before each change made from the bar since the shell started (as SetBarLayout
    // takes them, in JSON, newest last). Undo sends the last one back: an island removed, moved
    // or resized, an option changed, or the whole bar reset.
    property var undoStack: []
    readonly property bool canUndo: undoStack.length > 0
    readonly property int undoMax: 30

    function _send(setting) {
        Bridge.call("SetBarLayout", [setting]).then(function () {
            root.error = "";
        }).catch(function (e) {
            root.error = String(e);
            root.trayOrderPending = null;
            console.warn("uq[BAR-001] bar layout refused: " + e);
        });
    }

    // `was`: the island chosen before this change, when the change moved the choice itself.
    function save(next, was) {
        if (next === null || next === undefined)
            return false;
        var to = L.toSetting(next), from = L.toSetting(layout);
        if (JSON.stringify(to) !== JSON.stringify(from))
            undoStack = Parts.pushUndo(undoStack, from, undoMax, was === undefined ? selected : was);
        _send(to);
        return true;
    }

    // Take back the last change, with the island that was chosen then chosen again. False
    // when there is none.
    function undo() {
        var prev = Parts.lastUndo(undoStack);
        if (prev === null)
            return false;
        undoStack = undoStack.slice(0, undoStack.length - 1);
        selected = editing ? prev.selected : "";
        _send(prev.layout);
        return true;
    }

    function move(zone, index, dir) {
        var next = L.move(layout, zone, index, dir), was = selected;
        if (next !== null && selected === L.key(zone, index)) {
            var at = L.find(next, layout[zone][index].id);
            // Separators share an id: follow by position instead.
            if (layout[zone][index].id === L.SEPARATOR || at === null)
                at = _followMove(zone, index, dir);
            if (at !== null)
                selected = L.key(at.zone, at.index);
        }
        return save(next, was);
    }
    function _followMove(zone, index, dir) {
        var zi = L.ZONES.indexOf(zone), to = index + dir;
        if (to >= 0 && to < layout[zone].length)
            return { zone: zone, index: to };
        var nz = L.ZONES[zi + dir];
        return nz === undefined ? null : { zone: nz, index: dir < 0 ? layout[nz].length : 0 };
    }

    // Drop the island at zone/index on drop point `pt` (barlayout.js dropPoints).
    function drop(zone, index, pt) {
        var next = L.dropEdit(layout, zone, index, pt), was = selected;
        if (next !== null && pt !== null) {
            var to = pt.index - (pt.zone === zone && pt.index > index ? 1 : 0);
            selected = L.key(pt.zone, Math.min(to, next[pt.zone].length - 1));
        }
        return save(next, was);
    }

    // Send the island at zone/index to another zone (barlayout.js moveZone).
    function moveZone(zone, index, toZone) {
        var next = L.moveZone(layout, zone, index, toZone), was = selected;
        if (next !== null && selected === L.key(zone, index))
            selected = L.key(toZone, L.zoneEntry(next, toZone) - (toZone === "end" ? 0 : 1));
        return save(next, was);
    }

    function remove(zone, index) {
        var was = selected;
        if (selected === L.key(zone, index))
            selected = "";
        return save(L.remove(layout, zone, index), was);
    }

    // Remove island `id` wherever it is.
    function removeId(id) {
        var at = L.find(layout, id);
        return at !== null && remove(at.zone, at.index);
    }

    function add(id, zone, index) {
        return save(L.add(layout, id, zone, index));
    }

    // Add island `id` just before island `near` (or at the end of the right zone).
    function addBefore(id, near) {
        var at = L.find(layout, near);
        return at !== null ? add(id, at.zone, at.index) : add(id, "end");
    }

    // `units` only for a Custom size (its width in Icon sizes).
    function setSize(zone, index, size, units) {
        return save(L.setSize(layout, zone, index, size, units));
    }

    // Change the text style of the island at zone/index (barlayout.js setText).
    // Turn "Fill the rest" on or off for the island at zone/index (barlayout.js fillOf).
    function setFill(zone, index, on) {
        return save(L.setFill(layout, zone, index, on));
    }

    function setText(zone, index, t) {
        return save(L.setText(layout, zone, index, t));
    }

    // Give every island its own text style (barlayout.js setText), or with null take them all
    // back to the all-islands text; the same size on every island but the separators.
    function setTextAll(t) {
        return save(L.setTextAll(layout, t));
    }
    // The text style of every island that has none of its own (options.all.text, saved).
    readonly property var allText: L.allText(layout)
    function setAllText(t) {
        return save(L.withAllText(layout, t));
    }
    function setSizeAll(size) {
        return save(L.setSizeAll(layout, size));
    }

    function setOptions(island, opts) {
        return save(L.withOptions(layout, island, opts));
    }

    // The order of other apps' icons as dragged on the bar (logic/trayorder.js keys), with a
    // drag's result in use at once, before uqd's SettingsChanged brings it back.
    property var trayOrderPending: null
    readonly property var trayOrder: trayOrderPending !== null ? trayOrderPending
        : (options.tray && options.tray.order ? options.tray.order : [])
    onOptionsChanged: trayOrderPending = null
    function setTrayOrder(order) {
        if (order === null || order === undefined)
            return false;
        trayOrderPending = order;
        return setOptions("tray", { order: order });
    }

    // Back to a new user's bar; the islands' options stay.
    function reset() {
        var was = selected;
        selected = "";
        return save({
            start: [{ id: "system" }, { id: "work" }], center: [],
            end: [{ id: "clock" }, { id: "notif" }, { id: "security" }, { id: "tray" }, { id: "status" }],
            options: layout.options
        }, was);
    }
}
