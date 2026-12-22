pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Services.Pipewire
import "../core"
import "../logic/quick.js" as Q
import "../logic/quickui.js" as U

// The volume of each app that is playing sound, with mute. App and track names are untrusted:
// UqText only, elided. Nothing shows while nothing plays.
ColumnLayout {
    id: root

    // Set by QuickSettings: the window is open. Nodes are only tracked while it is.
    property bool active: false
    readonly property var streams: active ? U.playingNodes(Pipewire.nodes.values, 8) : []

    visible: streams.length > 0
    spacing: Theme.gapIn


    PwObjectTracker {
        objects: root.streams
    }

    UqText {
        text: "Apps"
        color: Theme.textMuted
        font.bold: true
    }
    Repeater {
        model: root.streams
        delegate: RowLayout {
            id: row
            required property var modelData
            readonly property var audio: modelData ? modelData.audio : null
            readonly property string name: U.playingName(modelData)
            Layout.fillWidth: true
            spacing: Theme.gapIn * 2

            function put(v) {
                var r = row.audio ? U.volumeSet(row.audio.volume, v, row.audio.muted) : null;
                if (r === null)
                    return;
                row.audio.volume = r.volume;
                if (r.unmute)
                    row.audio.muted = false;
            }

            UqChip {
                readonly property bool muted: row.audio ? row.audio.muted : false
                Layout.preferredWidth: 28
                Layout.preferredHeight: 28
                label: muted ? "🔇" : "🔊"
                said: (muted ? "Unmute " : "Mute ") + row.name
                selected: muted
                onActivated: if (row.audio) row.audio.muted = !row.audio.muted
            }
            UqText {
                Layout.preferredWidth: 90
                text: row.name
            }
            QsSlider {
                Layout.fillWidth: true
                value: row.audio ? row.audio.volume : 0
                dim: row.audio ? row.audio.muted : false
                Accessible.name: "Volume of " + row.name
                onMoved: function (v) { row.put(v); }
                onStepped: function (dir) { if (row.audio) row.put(Q.volumeStep(row.audio.volume, dir)); }
            }
            UqText {
                Layout.preferredWidth: 34
                horizontalAlignment: Text.AlignRight
                text: row.audio ? Math.round(row.audio.volume * 100) + "%" : ""
                color: Theme.textMuted
            }
        }
    }
}
