import QtQuick
import Quickshell
import Quickshell.Hyprland
import "../core"
import "../osk"

// Where the keyboard-and-controller doors come in. The shortcuts are uQ's own (Settings ›
// Shortcuts: Alt+Tab, Alt+Shift+Tab, Super+Tab, Alt+Space, SUPER+B); uqpad sends the controller's home
// button as the shell surface "switcher"; Hyprland's custom events come from generated.lua
// (crates/uq-core/src/lua/input.lua): uq-switch:pick when Alt comes up, and
// uq-arrange:begin|move|size|end around the arrange key mode. No windows here.
Scope {
    id: root

    GlobalShortcut {
        appid: "uq"
        name: "switcher"
        description: "Switch windows"
        onPressed: if (!Bridge.locked) InputBus.switcher("next")
    }
    GlobalShortcut {
        appid: "uq"
        name: "switcher-back"
        description: "Switch windows, backwards"
        onPressed: if (!Bridge.locked) InputBus.switcher("prev")
    }
    GlobalShortcut {
        appid: "uq"
        name: "switcher-app"
        description: "Switch between the app's windows"
        onPressed: if (!Bridge.locked) InputBus.switcher("app")
    }
    GlobalShortcut {
        appid: "uq"
        name: "overview"
        description: "Show every workspace and its windows"
        onPressed: if (!Bridge.locked) InputBus.overview()
    }
    GlobalShortcut {
        appid: "uq"
        name: "shortcuts"
        description: "Show the keyboard shortcuts"
        onPressed: if (!Bridge.locked) InputBus.shortcutGuide()
    }
    GlobalShortcut {
        appid: "uq"
        name: "bar-focus"
        description: "Move around the bar with the keyboard"
        onPressed: if (!Bridge.locked) InputBus.barFocus()
    }
    GlobalShortcut {
        appid: "uq"
        name: "radial"
        description: "Open uqRadial, the ring of shortcuts"
        onPressed: if (!Bridge.locked) InputBus.radial("toggle")
    }
    GlobalShortcut {
        appid: "uq"
        name: "window-menu"
        description: "Open the window's menu"
        onPressed: {
            console.log("uq-input: window menu key");
            if (!Bridge.locked)
                InputBus.windowMenu();
        }
    }

    // After the surface's layer has gone and Hyprland has refocused on its own.
    property string backTo: ""
    Timer {
        id: backSoon
        interval: 80
        onTriggered: {
            if (root.backTo !== "")
                Bridge.call("Dispatch", ["focus_window", { address: root.backTo, keep_pointer: true }])
                    .catch(function (e) { console.warn("uq[WIN-001] give the keyboard back: " + e); });
            root.backTo = "";
        }
    }
    Connections {
        target: InputBus
        function onGiveBack(address) {
            root.backTo = address || "";
            backSoon.restart();
        }
    }

    // uqRadial's items, by the names of the shortcuts (InputBus.shortcut).
    Connections {
        target: InputBus
        function onShortcut(name) {
            if (Bridge.locked)
                return;
            if (name === "switcher")
                InputBus.switcher("toggle");
            else if (name === "overview")
                InputBus.overview();
            else if (name === "window-menu")
                InputBus.windowMenu();
            else if (name === "osk")
                OskState.toggle();
        }
    }

    Connections {
        target: PadLink
        function onEvent(what, verb, name) {
            if (what === "shell" && verb === "toggle" && name === "switcher" && !Bridge.locked)
                InputBus.switcher("toggle");
        }
    }

    Connections {
        target: Hyprland
        function onRawEvent(event) {
            if (event.name !== "custom")
                return;
            var d = String(event.data || "");
            if (d === "uq-switch:pick") {
                if (InputBus.switching)
                    InputBus.switcher("pick");
                else if (Date.now() - InputBus.switchedAt > InputBus.altUpGrace)
                    InputBus.altUpAt = Date.now();
            } else if (d.indexOf("uq-arrange:") === 0) {
                var what = d.substring(11);
                if (what === "begin") {
                    InputBus.arrangeMode = "move";
                    InputBus.arranging = true;
                } else if (what === "end") {
                    InputBus.arranging = false;
                } else if (what === "move" || what === "size") {
                    InputBus.arrangeMode = what;
                }
            }
        }
    }
}
