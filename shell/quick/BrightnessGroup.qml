import QtQuick
import QtQuick.Layouts
import "../core"
import "../brightness"
import "../logic/screens.js" as S

// Quick settings: the brightness sliders, for a laptop's own screen and for the desktop monitors
// turned on in Settings › Displays. Hidden when there is neither.
ColumnLayout {
    id: root

    // Set by QuickSettings: the window is open. Closing it drops a pending write.
    property bool active: false
    property int pendingBrightness: -1

    readonly property bool together: Monitors.several && Monitors.linked
    property var ids: []
    readonly property string idsKey: JSON.stringify(Monitors.list.map(s => s.id))
    onIdsKeyChanged: ids = JSON.parse(idsKey)

    visible: Brightness.available || Monitors.list.length > 0
    spacing: Theme.gapIn * 2

    function wipe() {
        pendingBrightness = -1;
        brightRetry.stop();
    }

    // One `uqctl brightness` at a time: while one runs, keep the latest value and retry shortly, so a
    // drag lands on where the handle stopped without queueing a process per move.
    function setBrightness(fraction) {
        pendingBrightness = Math.round(fraction * 100);
        flushBrightness();
    }
    function flushBrightness() {
        if (pendingBrightness < 0)
            return;
        if (Brightness.set(pendingBrightness))
            pendingBrightness = -1;
        else if (Brightness.available)
            brightRetry.restart();
        else
            pendingBrightness = -1;
    }

    onActiveChanged: if (!active) wipe()

    Timer {
        id: brightRetry
        interval: 60
        onTriggered: root.flushBrightness()
    }

    UqText {
        text: "Brightness"
        color: Theme.textMuted
        font.bold: true
    }

    // Every screen at once: moving it brings them all to the same level.
    BrightnessRow {
        objectName: "brightnessAll"
        visible: root.together
        percent: S.together(Monitors.list, Brightness.available, Brightness.percent)
        onMoved: function (v) {
            if (Brightness.available)
                root.setBrightness(v);
            Monitors.setAll(v * 100);
        }
        onStepped: function (dir) { Monitors.step(dir); }
    }
    BrightnessRow {
        objectName: "brightnessPanel"
        visible: Brightness.available && !root.together
        label: Monitors.several ? "Built-in screen" : ""
        percent: Brightness.percent
        onMoved: function (v) { root.setBrightness(v); }
        onStepped: function (dir) { Brightness.step(dir); }
    }
    Repeater {
        // By id, so a level that changes under a drag doesn't replace the slider being dragged.
        model: root.together ? [] : root.ids
        delegate: BrightnessRow {
            id: row
            required property string modelData
            readonly property var monitor: Monitors.list.find(s => s.id === modelData) || ({ label: "", percent: 0 })
            label: Monitors.several ? monitor.label : ""
            percent: monitor.percent
            onMoved: function (v) { Monitors.set(row.modelData, v * 100); }
            onStepped: function (dir) { Monitors.set(row.modelData, row.percent + dir * 5); }
        }
    }
    ToggleRow {
        objectName: "brightnessLinked"
        visible: Monitors.several
        label: "Same on every screen"
        glyph: "🔗"
        on: Monitors.linked
        onToggled: Bridge.call("SetSetting", ["brightness.linked", !Monitors.linked]).catch(function (e) {
            console.warn("uq[QUICK-001] brightness of every screen: " + e);
        })
    }
}
