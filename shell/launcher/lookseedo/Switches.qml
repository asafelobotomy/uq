import QtQuick
import Quickshell
import "../../core"
import "../../clip"
import "../../input"
import "../../notif"
import "../../services"
import "../../logic/night.js" as N

// The shell's own switches and tools in look=see>do_'s Commands group (logic/commands.js has
// their names): what is on now, and doing one. look=see>do_ is already closing when run() is
// called; the tools that show the screen wait until it has gone.
QtObject {
    id: root

    /// App sets, read when look=see>do_ opens (load()).
    property var sets: []
    function load() {
        ClearVoice.look();
        Bridge.call("AppSets", ["list", ""]).then(function (v) {
            root.sets = Array.isArray(v) ? v : [];
        }).catch(function () { root.sets = []; });
    }

    readonly property int gone: Motion.base + 80

    function _slideshow() {
        var outputs = Settings.values && Settings.values.wallpaper ? Settings.values.wallpaper.outputs : null;
        for (var name in outputs || {})
            if (outputs[name] && typeof outputs[name].folder === "string" && outputs[name].folder !== "")
                return true;
        return false;
    }

    // For Commands.search: which switches are on, and whether there is a slideshow to move on.
    function state() {
        return {
            dark: Theme.variant !== "light",
            dnd: NotifBackend.dnd,
            night: N.values(Settings.values ? Settings.values.night : undefined).enabled,
            voice: ClearVoice.on,
            voiceReady: ClearVoice.ready || ClearVoice.on,
            recording: Recording.active,
            slideshow: root._slideshow()
        };
    }

    function run(what) {
        var now = state();
        if (what.indexOf("clip:") === 0) {
            ClipState.copy(Number(what.slice(5)));
            return;
        }
        switch (what) {
        case "dark":
            Bridge.call("GetTheme", []).then(function (t) {
                return Bridge.call("SetTheme", [t.name, now.dark ? "light" : "dark"]);
            }).catch(function (e) {
                console.warn("uq[SHELL-001] switching between dark and light mode failed: " + e);
            });
            break;
        case "dnd":
            NotifBackend.setDnd(!now.dnd);
            break;
        case "night":
            Bridge.call("SetSetting", ["night.enabled", !now.night]).catch(function (e) {
                console.warn("uq[QUICK-001] night light: " + e);
            });
            break;
        case "voice":
            ClearVoice.set(!now.voice).catch(function (e) {
                console.warn("uq[SHELL-001] clear voice: " + e);
            });
            break;
        case "wallpaper":
            InputBus.nextWallpaper();
            break;
        case "record":
            if (now.recording)
                Recording.stop();
            else
                root._later(["uq-record"]);
            break;
        case "shot":
            root._later(["uq-screenshot", "print"]);
            break;
        case "shot3":
        case "shot10":
            root._later(["uq-screenshot", "after", what.slice(4)]);
            break;
        case "color":
            root._later(["uqctl", "read", "color"]);
            break;
        case "read":
            root._later(["uqctl", "read", "pick"]);
            break;
        case "overview":
            root._later("overview");
            break;
        case "keys":
            root._later("keys");
            break;
        case "desktop":
            Quickshell.execDetached(["hyprctl", "eval", "uq.show_desktop()"]);
            break;
        case "clipboard":
            ClipState.show();
            break;
        }
    }

    function _later(command) {
        later.command = command;
        later.restart();
    }

    property Timer later: Timer {
        // The command to start, or the name of a surface of the shell's.
        property var command: null
        interval: root.gone
        onTriggered: {
            if (command === "overview")
                InputBus.overview();
            else if (command === "keys")
                InputBus.shortcutGuide();
            else
                Quickshell.execDetached(command);
        }
    }
}
