import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Services.Mpris
import "../input"
import "../logic/quick.js" as Q

// The media keys, routed from Hyprland global shortcuts (base.lua and the Shortcuts page bind
// `uq:media-next`, `uq:media-play-pause`, `uq:media-previous`, locked) to the playing player
// through Quickshell's Mpris, in place of playerctl. The playing player wins, else the first, as
// the Now playing island shows. No windows in here, so it also loads headless.
Scope {
    id: root

    // True once the three shortcuts exist with the names base.lua uses.
    readonly property bool routed: nextKey.name === "media-next"
        && playKey.name === "media-play-pause" && prevKey.name === "media-previous"

    function press(key) {
        const p = Q.mediaKeyPlayer(Mpris.players.values);
        const m = Q.mediaKeyMethod(p, key);
        if (m !== "")
            p[m]();
    }

    // uqRadial's items run these by name, as the keys do.
    Connections {
        target: InputBus
        function onShortcut(name) {
            if (name === "media-next")
                root.press("next");
            else if (name === "media-play-pause")
                root.press("play-pause");
            else if (name === "media-previous")
                root.press("previous");
        }
    }

    GlobalShortcut {
        id: nextKey
        appid: "uq"
        name: "media-next"
        description: "Next track"
        onPressed: root.press("next")
    }
    GlobalShortcut {
        id: playKey
        appid: "uq"
        name: "media-play-pause"
        description: "Play or pause"
        onPressed: root.press("play-pause")
    }
    GlobalShortcut {
        id: prevKey
        appid: "uq"
        name: "media-previous"
        description: "Previous track"
        onPressed: root.press("previous")
    }
}
