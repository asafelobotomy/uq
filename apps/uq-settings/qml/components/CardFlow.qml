// The cards of a SettingsTab, in `columns` columns that each stack on their own (a short card
// leaves no gap under it beside a tall one). Each card goes to the shortest column, so the order
// still reads left to right, top to bottom; a `wide` card starts below everything before it and
// spans every column. Anything else (an app page's own column of cards) is placed the same way,
// one column wide unless its Layout.columnSpan asks for more, as the GridLayout this replaced did.
// A Repeater itself takes no room; the cards it makes are placed like any other.
import QtQuick
import QtQuick.Layouts

Item {
    id: flow

    property int columns: 1
    property real columnSpacing: 0
    property real rowSpacing: 0

    // Each card once: its height and visibility move the cards after it.
    property var watched: []

    function placeable(c) {
        return !!c && !(c.delegate !== undefined && c.count !== undefined);
    }
    function spans(c) {
        return c.isSettingsCard === true ? c.wide === true : c.Layout.columnSpan > 1;
    }

    function watch() {
        for (let i = 0; i < flow.children.length; i++) {
            const c = flow.children[i];
            if (!flow.placeable(c) || flow.watched.indexOf(c) >= 0)
                continue;
            flow.watched.push(c);
            c.implicitHeightChanged.connect(flow.schedule);
            c.visibleChanged.connect(flow.schedule);
        }
        flow.schedule();
    }

    function schedule() {
        // Made in the background (PageWarmer's incubator), a change can arrive before the
        // functions are there; Component.onCompleted places the cards then.
        if (typeof flow.place === "function")
            Qt.callLater(flow.place);
    }

    function place() {
        const n = Math.max(1, flow.columns);
        const colW = Math.max(0, (flow.width - (n - 1) * flow.columnSpacing) / n);
        const tops = [];
        for (let k = 0; k < n; k++)
            tops.push(0);
        for (let i = 0; i < flow.children.length; i++) {
            const c = flow.children[i];
            if (!flow.placeable(c) || !c.visible)
                continue;
            if (flow.spans(c) && n > 1) {
                const top = Math.max(...tops);
                c.x = 0;
                c.y = top;
                c.width = flow.width;
                for (let k = 0; k < n; k++)
                    tops[k] = top + c.implicitHeight + flow.rowSpacing;
            } else {
                let col = 0;
                for (let k = 1; k < n; k++)
                    if (tops[k] < tops[col] - 1)
                        col = k;
                c.x = col * (colW + flow.columnSpacing);
                c.y = tops[col];
                c.width = colW;
                tops[col] += c.implicitHeight + flow.rowSpacing;
            }
            c.height = c.implicitHeight;
        }
        flow.implicitHeight = Math.max(0, Math.max(...tops) - flow.rowSpacing);
    }

    height: implicitHeight
    onChildrenChanged: if (typeof flow.watch === "function") flow.watch()
    onWidthChanged: if (typeof flow.schedule === "function") flow.schedule()
    onColumnsChanged: if (typeof flow.schedule === "function") flow.schedule()
    Component.onCompleted: flow.watch()
}
