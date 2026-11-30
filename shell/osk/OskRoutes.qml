import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland

// What opens the on-screen keyboard from outside the shell: the Hyprland global shortcut
// `uq:osk` and the shell IPC target `osk` (`uqctl osk show|hide|toggle` calls it). No windows in
// here, so it also loads headless.
Scope {
    id: root

    readonly property bool routed: key.appid === "uq" && key.name === "osk" && ipc.target === "osk"

    GlobalShortcut {
        id: key
        appid: "uq"
        name: "osk"
        description: "Show or hide the on-screen keyboard"
        onPressed: OskState.toggle()
    }

    IpcHandler {
        id: ipc
        target: "osk"

        function show(): string {
            OskState.show();
            return OskState.open ? "ok" : "ignored";
        }
        function hide(): string {
            OskState.hide();
            return "ok";
        }
        function toggle(): string {
            OskState.toggle();
            return "ok";
        }
        function state(): string {
            return OskState.open ? "open" : "closed";
        }
    }
}
