import QtQuick
import QtTest
import "../../shell/logic/privacy.js" as P

TestCase {
    name: "privacy"

    // PwNodeType's bits as Quickshell 0.3.2 reports them (AudioInStream = 13, live check).
    readonly property int audio: 1
    readonly property int video: 2
    readonly property int stream: 4
    readonly property int source: 8
    readonly property int sink: 16
    readonly property int audioIn: audio | stream | source
    readonly property int audioOut: audio | stream | sink
    readonly property int videoIn: video | stream | source
    readonly property var flags: ({ audio: audio, audioIn: audioIn, videoIn: videoIn })

    function node(name, type, props) {
        return { name: name, type: type, properties: props || {} };
    }

    function test_microphone_apps() {
        var nodes = [
            node("alsa_input.usb", audio | source),                              // the microphone itself
            node("speakers", audio | sink),                                     // an output device
            node("firefox", audioIn, { "application.name": "Firefox" }),
            node("firefox2", audioIn, { "application.name": "Firefox" }),
            node("spotify", audioOut, { "application.name": "Spotify" }),       // playback
            node("peak", audioIn, { "application.name": "pavucontrol", "stream.monitor": "true" }),
            node("qs", audioIn, { "application.process.binary": "quickshell" }),
            node("cam", videoIn, { "application.name": "OBS" }),                // video in
            node("v4l2", video | source)                                        // the camera itself
        ];
        compare(P.micApps(P.captureStreams(nodes, flags)), ["Firefox"]);
        compare(P.videoStreams(nodes, flags).map(P.appName), ["OBS"]);
        compare(P.micApps([]), []);
    }

    function test_unbound_stream_uses_its_node_name() {
        compare(P.micApps(P.captureStreams([node("Discord", audioIn)], flags)), ["Discord"]);
        compare(P.micApps(P.captureStreams([node("uq_clear_voice.input", audioIn), node("Discord", audioIn)], flags)), ["Discord"]);
    }

    function test_screen_shares() {
        compare(P.screenShares([node("xdph-streaming-1", video | source), node("xdph-streaming-2", video | source),
                                node("v4l2_input", video | source)]), 2);
        compare(P.screenShares(null), 0);
    }

    function test_parse_camera() {
        compare(P.parseCamera('[{"pid":4,"app":"zoom"}]'), [{ pid: 4, app: "zoom" }]);
        compare(P.parseCamera('{"pid":4}'), []);
        compare(P.parseCamera('[{"pid":4}]'), []);
        compare(P.parseCamera("not json"), []);
    }

    function test_camera_apps() {
        // Apps holding the camera themselves.
        compare(P.cameraApps([{ app: "zoom" }, { app: "zoom" }], [], false), ["zoom"]);
        // Only PipeWire holds it: the apps reading video through PipeWire.
        compare(P.cameraApps([{ app: "pipewire" }], ["Firefox"], false), ["Firefox"]);
        compare(P.cameraApps([{ app: "pipewire" }], [], false), ["An app"]);
        // Nothing holds it.
        compare(P.cameraApps([], ["OBS"], true), []);
        // uQ's own processes never count.
        compare(P.cameraApps([{ app: "quickshell" }], [], false), []);
    }

    function test_rows_and_spoken() {
        var rows = P.rows(["Firefox"], ["zoom"], 1);
        compare(rows.map(function (r) { return r.kind; }), ["mic", "camera", "screen"]);
        compare(P.spoken(rows), "In use: Microphone (Firefox), Camera (zoom), Screen shared");
        compare(P.rows([], [], 2)[0].label, "2 screens shared");
        compare(P.spoken(P.rows([], [], 0)), "");
    }
}
