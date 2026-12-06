pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Hyprland
import "../core"
import "../services"
import "../logic/closebtn.js" as CloseBtn
import "../logic/escclose.js" as Esc
import "../logic/shellprefs.js" as ShellPrefs

// Closing windows that give no way to: uQ's close button on floating windows whose app draws
// none (shell.close_buttons, logic/closebtn.js), and Esc on popup windows (shell.esc_close,
// logic/escclose.js). Both close the way the window's own button would (Hyprland asks the app to
// close; it may still ask to save). Each screen has a transparent surface on the Top layer
// (ButtonLayer) that takes input only over the buttons. Off while locked.
Scope {
    id: root

    readonly property var shell: Settings.values ? Settings.values.shell : null
    readonly property bool buttonsOn: ShellPrefs.closeButtons(shell) && !Bridge.locked
    readonly property string escMode: Esc.mode(shell)
    // Every window, as logic/closebtn.js reads them.
    property var windows: []
    property string windowsKey: ""
    // The popup waiting for its second Esc, and the one whose hint is shown.
    property var escState: Esc.idle()
    property string waiting: ""
    property string hinted: ""

    function rebuild() {
        var out = [], pids = {}, vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++) {
            var w = CloseBtn.fromIpc(vals[i].lastIpcObject);
            if (w === null)
                continue;
            out.push(w);
            pids[w.pid] = true;
            if (root.buttonsOn && w.floating)
                probe.want(w.pid, w.cls);
        }
        probe.keepOnly(pids);
        var key = JSON.stringify(out);
        if (key !== root.windowsKey) {
            root.windowsKey = key;
            root.windows = out;
        }
    }
    function windowAt(addr) {
        for (var i = 0; i < root.windows.length; i++)
            if (root.windows[i].address === addr)
                return root.windows[i];
        return null;
    }
    function isOpen(addr) {
        var vals = Hyprland.toplevels.values;
        for (var i = 0; i < vals.length; i++) {
            var w = CloseBtn.fromIpc(vals[i].lastIpcObject);
            if (w !== null && w.address === addr)
                return true;
        }
        return false;
    }
    function close(addr) {
        console.log("uq-esc: close " + addr);
        root.hinted = "";
        Bridge.call("Dispatch", ["close", { address: addr }])
            .catch(function (e) { console.warn("uq[WIN-001] close: " + e); });
    }
    function escPressed(addr) {
        var r = Esc.press(root.escState, addr, Date.now(), root.escMode);
        root.escState = r.state;
        if (r.action === "close") {
            root.close(addr);
        } else if (r.action === "wait") {
            root.hinted = "";
            root.waiting = addr;
            escWait.restart();
        }
    }

    FrameProbe {
        id: probe
    }

    Timer {
        id: escWait
        interval: Esc.WAIT
        onTriggered: {
            var addr = root.waiting;
            root.waiting = "";
            var r = Esc.settle(root.escState, addr, root.isOpen(addr), Date.now(), root.escMode);
            root.escState = r.state;
            if (r.action === "close") {
                root.close(addr);
            } else if (r.action === "hint") {
                console.log("uq-esc: hint " + addr);
                root.hinted = addr;
                HyprRefresh.request(null);
                hintTimer.restart();
            }
        }
    }
    Timer {
        id: hintTimer
        interval: Esc.AGAIN
        onTriggered: {
            root.hinted = "";
            root.escState = Esc.idle();
        }
    }

    Component.onCompleted: {
        rebuild();
        HyprRefresh.request(null);
    }
    onButtonsOnChanged: rebuild()
    Timer {
        id: debounce
        interval: 30
        onTriggered: root.rebuild()
    }
    Connections {
        target: Hyprland
        function onActiveToplevelChanged() { HyprRefresh.request(null); }
        function onRawEvent(event) {
            var addr = Esc.address(event.name, event.data);
            if (addr !== null) {
                root.escPressed(addr);
                return;
            }
            switch (event.name) {
            case "openwindow":
            case "closewindow":
            case "movewindowv2":
            case "changefloatingmode":
            case "fullscreen":
            case "workspacev2":
            case "activespecial":
            case "activespecialv2":
                HyprRefresh.request(null);
                break;
            case "activewindowv2":
                // Another window took the keyboard: a waiting second Esc no longer applies.
                if (root.hinted !== "" && "0x" + String(event.data) !== root.hinted) {
                    root.hinted = "";
                    root.escState = Esc.idle();
                }
                HyprRefresh.request(null);
                break;
            }
        }
    }
    Connections {
        target: Hyprland.toplevels
        function onValuesChanged() { debounce.restart(); }
    }
    Instantiator {
        model: Hyprland.toplevels.values
        delegate: Connections {
            required property var modelData
            target: modelData
            function onLastIpcObjectChanged() { debounce.restart(); }
        }
    }

    Variants {
        model: Quickshell.screens
        delegate: ButtonLayer {
            required property var modelData
            screen: modelData
            root: root
            own: probe.own
        }
    }
}
