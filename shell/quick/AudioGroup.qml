pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Services.Pipewire
import "../core"
import "../services"
import "../logic/quick.js" as Q
import "../logic/quickui.js" as U

// Quick settings and the sound dropdown: output volume, mute and device; microphone mute, input
// volume and device.
// Pipewire node labels (description / nickname / name) are untrusted: UqText only, elided.
// With no default sink (unplugged headphones, Pipewire not up) it shows "No output".
ColumnLayout {
    id: root

    // Set by QuickSettings: the window is open. Nodes are only tracked while it is.
    property bool active: false

    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var source: Pipewire.defaultAudioSource
    readonly property var sinkAudio: sink && sink.audio ? sink.audio : null
    readonly property var sourceAudio: source && source.audio ? source.audio : null
    readonly property var sinks: U.sinkNodes(Pipewire.nodes.values)
    readonly property var sources: U.sourceNodes(Pipewire.nodes.values)
    readonly property var tracked: {
        if (!active)
            return [];
        var out = sinks.concat(sources);
        if (sink && out.indexOf(sink) < 0)
            out.push(sink);
        if (source && out.indexOf(source) < 0)
            out.push(source);
        return out;
    }

    spacing: Theme.gapIn * 2

    function wipe() {
        outPicker.expanded = false;
        inPicker.expanded = false;
    }

    // A slider move: raising from 0 while muted unmutes (quickui.volumeSet).
    function setVolume(audio, v) {
        if (!audio)
            return;
        var r = U.volumeSet(audio.volume, v, audio.muted);
        if (r === null)
            return;
        audio.volume = r.volume;
        if (r.unmute)
            audio.muted = false;
    }
    function stepVolume(audio, dir) {
        if (audio)
            setVolume(audio, Q.volumeStep(audio.volume, dir));
    }

    onActiveChanged: if (!active) wipe()

    PwObjectTracker {
        objects: root.tracked
    }

    // --- shared controls ---
    component IconButton: UqPick {
        id: b
        property string glyph: ""
        property bool on: false
        signal clicked()

        implicitWidth: 28
        implicitHeight: 28
        selected: on
        hovered: bMouse.containsMouse
        rest: Theme.surfaceAlt
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.onPressAction: b.clicked()
        Keys.onSpacePressed: b.clicked()
        Keys.onReturnPressed: b.clicked()

        UqText {
            anchors.centerIn: parent
            text: b.glyph
            color: b.ink
            font.pixelSize: Theme.fontSize + 2
        }
        MouseArea {
            id: bMouse
            anchors.fill: parent
            hoverEnabled: true
            onClicked: b.clicked()
        }
    }

    UqText {
        text: "Output"
        color: Theme.textMuted
        font.bold: true
    }

    // --- output ---
    UqText {
        // The device chooser below says "Choose output" when sinks exist but none is default.
        visible: root.sinkAudio === null && root.sinks.length === 0
        Layout.fillWidth: true
        text: "No output"
        color: Theme.textMuted
    }
    RowLayout {
        visible: root.sinkAudio !== null
        Layout.fillWidth: true
        spacing: Theme.gapIn * 2

        IconButton {
            readonly property bool muted: root.sinkAudio ? root.sinkAudio.muted : false
            glyph: muted ? "🔇" : "🔊"
            on: muted
            Accessible.name: muted ? "Unmute output" : "Mute output"
            onClicked: if (root.sinkAudio) root.sinkAudio.muted = !root.sinkAudio.muted
        }
        QsSlider {
            Layout.fillWidth: true
            value: root.sinkAudio ? root.sinkAudio.volume : 0
            dim: root.sinkAudio ? root.sinkAudio.muted : false
            Accessible.name: "Output volume"
            onMoved: function (v) { root.setVolume(root.sinkAudio, v); }
            onStepped: function (dir) { root.stepVolume(root.sinkAudio, dir); }
        }
        UqText {
            Layout.preferredWidth: 34
            horizontalAlignment: Text.AlignRight
            text: root.sinkAudio ? Math.round(root.sinkAudio.volume * 100) + "%" : ""
            color: Theme.textMuted
        }
    }

    // Output device: the current sink, opening to the list of hardware sinks.
    DevicePicker {
        id: outPicker
        objectName: "outputPicker"
        Layout.fillWidth: true
        nodes: root.sinks
        current: root.sink
        kind: "output"
        onChosen: function (node) { Pipewire.preferredDefaultAudioSink = node; }
    }

    // --- input ---
    UqText {
        visible: root.sourceAudio !== null || root.sources.length > 0
        Layout.topMargin: Theme.gapIn
        text: "Input"
        color: Theme.textMuted
        font.bold: true
    }
    RowLayout {
        visible: root.sourceAudio !== null
        Layout.fillWidth: true
        spacing: Theme.gapIn * 2

        IconButton {
            readonly property bool muted: root.sourceAudio ? root.sourceAudio.muted : false
            glyph: muted ? "🚫" : "🎤"
            on: muted
            Accessible.name: muted ? "Unmute microphone" : "Mute microphone"
            onClicked: if (root.sourceAudio) root.sourceAudio.muted = !root.sourceAudio.muted
        }
        QsSlider {
            Layout.fillWidth: true
            value: root.sourceAudio ? root.sourceAudio.volume : 0
            dim: root.sourceAudio ? root.sourceAudio.muted : false
            Accessible.name: "Input volume"
            onMoved: function (v) { root.setVolume(root.sourceAudio, v); }
            onStepped: function (dir) { root.stepVolume(root.sourceAudio, dir); }
        }
        UqText {
            Layout.preferredWidth: 34
            horizontalAlignment: Text.AlignRight
            text: root.sourceAudio ? Math.round(root.sourceAudio.volume * 100) + "%" : ""
            color: Theme.textMuted
        }
    }

    // Input device: the current microphone, opening to the list of hardware inputs.
    DevicePicker {
        id: inPicker
        objectName: "inputPicker"
        Layout.fillWidth: true
        nodes: root.sources
        current: root.source
        kind: "input"
        onChosen: function (node) { Pipewire.preferredDefaultAudioSource = node; }
    }

    ToggleRow {
        objectName: "clearVoice"
        visible: root.sources.length > 0 && (ClearVoice.ready || ClearVoice.on)
        label: "Clear voice"
        glyph: "✨"
        on: ClearVoice.on
        onToggled: ClearVoice.set(!on).catch(function (e) {
            console.warn("uq[QUICK-001] clear voice: " + e);
        })
    }
}
