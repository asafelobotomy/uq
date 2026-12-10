pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pipewire
import "../logic/privacy.js" as P

// What is using the microphone, a camera or a shared screen right now, for the Status island's
// privacy indicator. Sound and screen sharing come from the PipeWire graph; cameras from uqd's
// $XDG_RUNTIME_DIR/uq-camera.json, because most apps open /dev/video* without PipeWire
// (uqd follows the opens with inotify, crates/uqd/src/camera_use.rs). Nothing polls.
Singleton {
    id: root

    readonly property var nodes: Pipewire.nodes.values
    // Quickshell names AudioInStream but not its video twin: same bits with Video for Audio.
    readonly property var flags: ({
        audio: PwNodeType.Audio,
        audioIn: PwNodeType.AudioInStream,
        videoIn: (PwNodeType.AudioInStream & ~PwNodeType.Audio) | PwNodeType.Video
    })
    readonly property var captures: P.captureStreams(nodes, flags)
    readonly property var videos: P.videoStreams(nodes, flags)
    readonly property int screens: P.screenShares(nodes)
    property var cameraUsers: []

    readonly property var mic: P.micApps(captures)
    readonly property var camera: P.cameraApps(cameraUsers, videos.map(P.appName), screens > 0)
    readonly property var rows: P.rows(mic, camera, screens)
    readonly property bool active: rows.length > 0
    readonly property string spoken: P.spoken(rows)

    // Stream properties (the app's name, peak monitors) are only there once bound.
    property PwObjectTracker tracker: PwObjectTracker {
        objects: root.captures.concat(root.videos)
    }

    property FileView cameraFile: FileView {
        path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/uq-camera.json"
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: root.cameraUsers = P.parseCamera(text())
        onLoadFailed: root.cameraUsers = []
    }
}
