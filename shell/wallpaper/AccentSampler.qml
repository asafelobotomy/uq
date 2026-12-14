import QtQuick
import Quickshell
import "../core"
import "../logic/wallpaper.js" as W

// "From wallpaper" accents (Settings › Appearance › Accent colour): reads the main colours of
// the wallpaper on the main screen and tells uqd (SetWallpaperColors), which picks the liveliest
// and re-themes. Runs only while that accent is chosen. A solid colour is sent as it is; uQ's
// own backdrop sends nothing to pick from, so the theme's accent stays.
Item {
    id: root

    readonly property bool wanted: !!(Settings.values && Settings.values.appearance
        && Settings.values.appearance.accent === "wallpaper")
    readonly property var mainScreen: Outputs.primaryScreen(Quickshell.screens)
        || (Quickshell.screens.length > 0 ? Quickshell.screens[0] : null)
    readonly property var source: W.accentSource(root.mainScreen
        ? WallpaperShown.screens[root.mainScreen.name] : null)
    // Last list sent, so a re-read of the same picture asks nothing of uqd.
    property string sent: "\u0000"

    function report() {
        if (!root.wanted)
            return;
        var list = root.source.image !== "" ? W.hexColors(quantizer.colors)
            : W.hexColors(root.source.color !== "" ? [root.source.color] : []);
        // A picture still being read has no colours yet: wait for them.
        if (root.source.image !== "" && list.length === 0)
            return;
        var key = list.join(",");
        if (key === root.sent)
            return;
        root.sent = key;
        Bridge.call("SetWallpaperColors", [list]).catch(function () {
            // The bridge or uqd isn't up yet: try again shortly.
            root.sent = "\u0000";
            retry.restart();
        });
    }

    ColorQuantizer {
        id: quantizer
        source: root.wanted ? root.source.image : ""
        // Eight averaged colours of a 64-pixel copy: enough to find the liveliest, and quick.
        depth: 3
        rescaleSize: 64
        onColorsChanged: root.report()
    }

    Timer {
        id: retry
        interval: 5000
        onTriggered: root.report()
    }

    onWantedChanged: {
        root.sent = "\u0000";
        root.report();
    }
    onSourceChanged: root.report()
    Connections {
        target: Bridge
        function onEvent(name, data) {
            // uqd came back (or restarted): it may have lost nothing, but asking again is cheap.
            if (name === "UqdUp" || (name === "Hello" && data && data.uqd_up)) {
                root.sent = "\u0000";
                root.report();
            }
        }
    }
}
