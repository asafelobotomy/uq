pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Hyprland
import "../core"
import "../services"
import "../logic/overview.js" as O
import "../logic/switcher.js" as S

// What the overview shows while it is open (Overview.qml loads it): the search field, a card per
// workspace and the windows on them. See Overview.qml for the keys.
Item {
    id: root

    property var wins: WindowList.read()
    property string query: ""
    // The highlighted item, by its window's address or its card's key, so it keeps its place when
    // the windows change.
    property string current: ""
    readonly property int focusedId: Hyprland.focusedWorkspace ? Hyprland.focusedWorkspace.id : -1
    readonly property var spaces: Hyprland.workspaces.values.map(function (w) {
        return { id: w.id, monitor: w.monitor ? w.monitor.name : "" };
    })
    readonly property var cards: O.filter(O.cards(wins, spaces, focusedId), query)

    readonly property int gap: Theme.gapOut * 2
    readonly property int pad: Theme.gapOut
    readonly property int head: Math.round(Theme.fontSize * 3)
    readonly property var layout: O.grid(cards.length, board.width, board.height, gap,
        Math.max(1, width / Math.max(1, height)), head)
    readonly property var items: O.items(cards, layout, gap, pad, head)
    readonly property int index: items.findIndex(function (it) { return keyOf(it) === current; })
    property int dropCard: -1
    // The pointer that happens to rest on a window as it opens doesn't move the highlight.
    property double openedAt: Date.now()

    signal goWindow(var win, bool menu)
    signal goSpace(int id)
    signal cancelled()

    function keyOf(item) {
        return !item ? "" : item.win ? item.win.address : root.cards[item.card].key;
    }
    function itemOf(address) {
        return root.items.find(function (it) { return it.win && it.win.address === address; }) || null;
    }
    function begin() {
        var order = S.order(root.wins).map(function (w) { return w.address; });
        root.current = keyOf(root.items[O.start(root.items, order)]);
    }
    function step(how) {
        root.current = keyOf(root.items[O.step(root.items, root.index, how)]);
    }
    function point(key) {
        if (Date.now() - root.openedAt > 300)
            root.current = key;
    }
    function pick(menu) {
        var it = root.items[root.index];
        if (!it)
            return;
        if (it.win)
            root.goWindow(it.win, menu);
        else
            root.goSpace(root.cards[it.card].id);
    }

    function send(call, what) {
        Bridge.call("Dispatch", call).then(function () { HyprRefresh.request({ workspaces: true }); })
            .catch(function (e) { console.warn("uq[WIN-001] overview, " + what + ": " + e); });
    }
    // The tile goes to its new card at once; the next reading puts it right if Hyprland differs.
    function move(win, card) {
        var call = O.moveCall(win, card);
        if (!call)
            return;
        root.wins = root.wins.map(function (w) {
            if (w.address !== win.address)
                return w;
            var there = Object.assign({}, w);
            there.minimised = card.kind === "minimised";
            there.ws = there.minimised ? 0 : card.id;
            there.wsName = there.minimised ? "special:minimized" : String(card.id);
            return there;
        });
        console.log("uq-input: overview moves " + win.title + " to " + card.key);
        root.send(call, "move a window");
    }
    function moveTo(id) {
        var it = root.items[root.index];
        if (it && it.win)
            root.move(it.win, { kind: "space", id: id, key: "ws" + id });
    }
    function closeWindow(win) {
        if (win)
            root.send(["close", { address: win.address }], "close a window");
    }

    onItemsChanged: if (current !== "" && index < 0) Qt.callLater(keepOne)
    function keepOne() {
        if (root.index < 0 && root.items.length > 0)
            root.current = keyOf(root.items[0]);
    }
    Component.onCompleted: {
        root.begin();
        search.forceActiveFocus();
        HyprRefresh.request({ workspaces: true });
    }
    Connections {
        target: HyprRefresh
        function onSettled() { root.wins = WindowList.read(); }
    }
    // A window opened or closed while it is up.
    Connections {
        target: Hyprland.toplevels
        function onValuesChanged() { HyprRefresh.request({ workspaces: true }); }
    }

    function key(ev) {
        var k = ev.key, ctrl = ev.modifiers & Qt.ControlModifier;
        if (k === Qt.Key_Escape) {
            if (search.text !== "") {
                search.clear();
                root.query = "";
            } else {
                root.cancelled();
            }
        } else if (k === Qt.Key_Return || k === Qt.Key_Enter) {
            root.pick(false);
        } else if (k === Qt.Key_Menu || (k === Qt.Key_F10 && (ev.modifiers & Qt.ShiftModifier))) {
            root.pick(true);
        } else if (k === Qt.Key_Backtab || (k === Qt.Key_Tab && (ev.modifiers & Qt.ShiftModifier))) {
            root.step("prev");
        } else if (k === Qt.Key_Tab) {
            root.step("next");
        } else if (k === Qt.Key_Left) {
            root.step("left");
        } else if (k === Qt.Key_Right) {
            root.step("right");
        } else if (k === Qt.Key_Up) {
            root.step("up");
        } else if (k === Qt.Key_Down) {
            root.step("down");
        } else if (ctrl && k === Qt.Key_W) {
            var it = root.items[root.index];
            root.closeWindow(it ? it.win : null);
        } else if (ctrl && k >= Qt.Key_0 && k <= Qt.Key_9) {
            root.moveTo(k === Qt.Key_0 ? 10 : k - Qt.Key_0);
        } else {
            return;
        }
        ev.accepted = true;
    }

    MouseArea {
        anchors.fill: parent
        onClicked: root.cancelled()
    }

    UqInput {
        id: search
        objectName: "overviewSearch"
        anchors.horizontalCenter: parent.horizontalCenter
        y: Theme.gapOut * 2
        width: Math.min(parent.width * 0.4, Theme.fontSize * 40)
        height: Math.round(Theme.fontSize * 3)
        placeholder: "Type to find a window"
        Accessible.name: "Find a window"
        onEdited: function (text) { root.query = text; }
        onKeyed: function (ev) { root.key(ev); }
    }

    Item {
        id: board
        anchors {
            top: search.bottom; bottom: hint.top; left: parent.left; right: parent.right
            topMargin: Theme.gapOut * 2; bottomMargin: Theme.gapOut * 2
            leftMargin: parent.width * 0.04; rightMargin: parent.width * 0.04
        }

        // The cards and tiles, centred on the board.
        Item {
            id: field
            readonly property int rows: Math.ceil(root.cards.length / root.layout.cols)
            anchors.centerIn: parent
            width: root.layout.cols * root.layout.cardW + (root.layout.cols - 1) * root.gap
            height: rows * root.layout.cardH + (rows - 1) * root.gap

            Repeater {
                model: root.cards.length
                delegate: SpaceCard {
                    required property int index
                    readonly property var at: O.origin(index, root.layout, root.gap)
                    space: root.cards[index] || ({ key: "", kind: "space", label: "", monitor: "", wins: [] })
                    head: root.head
                    screens: Quickshell.screens.length > 1
                    dropHere: index === root.dropCard
                    focused: root.current === space.key
                    x: at.x
                    y: at.y
                    width: root.layout.cardW
                    height: root.layout.cardH
                    onHoveredIn: root.point(space.key)
                    onActivated: root.goSpace(space.id)
                }
            }
            Repeater {
                // By address, so a window keeps its tile (and its picture) as it moves.
                model: ScriptModel {
                    values: root.items.filter(function (it) { return it.win; }).map(function (it) { return it.win.address; })
                }
                delegate: WindowTile {
                    id: tile
                    required property string modelData
                    readonly property var item: root.itemOf(modelData)
                    // The last known place while the model catches up with a window that went.
                    property var last: item
                    onItemChanged: if (item) last = item
                    win: last.win
                    x: last.rect.x
                    y: last.rect.y
                    width: last.rect.w
                    height: last.rect.h
                    selected: root.current === modelData
                    Behavior on x { enabled: !tile.dragging; NumberAnimation { duration: Motion.base; easing.type: Motion.easing } }
                    Behavior on y { enabled: !tile.dragging; NumberAnimation { duration: Motion.base; easing.type: Motion.easing } }
                    onHoveredIn: root.point(modelData)
                    onActivated: root.goWindow(win, false)
                    onClosed: root.closeWindow(win)
                    onDraggedTo: function (px, py) { root.dropCard = O.cardAt(root.cards.length, root.layout, root.gap, px, py); }
                    onDropped: function (px, py) {
                        root.move(win, root.cards[O.cardAt(root.cards.length, root.layout, root.gap, px, py)] || null);
                    }
                }
            }
        }
        UqText {
            visible: root.cards.length === 0
            anchors.centerIn: parent
            text: "No window matches"
            color: Theme.textMuted
        }
    }

    UqText {
        id: hint
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Theme.gapOut
        width: Math.min(implicitWidth, parent.width - Theme.gapOut * 2)
        text: "Enter goes there  ·  Drag a window, or press Ctrl and a number, to move it  ·  Ctrl+W closes it  ·  Esc"
        color: Theme.textMuted
    }
}
