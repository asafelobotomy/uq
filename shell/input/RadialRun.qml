import QtQuick
import Quickshell
import "../core"

// Runs a uqRadial item (Radial.qml): the shell's own doors by their shortcut's name (InputBus
// .shortcut, the same `uq:<name>` the keyboard sends), programs and the owner's commands on
// their own, apps through the launcher, and window items on the window that had the keyboard.
QtObject {
    function fail(what, e) {
        console.warn("uq[PAD-005] uqRadial couldn't " + what + ": " + e);
    }

    function run(item, address) {
        var a = item.arg;
        switch (item.kind) {
        case "shell":
            InputBus.shortcut(String(a));
            break;
        case "exec":
            Quickshell.execDetached(a);
            break;
        case "cmd":
            Quickshell.execDetached(["sh", "-c", String(a)]);
            break;
        case "app":
            Bridge.call("Launch", [{ desktop_id: String(a) }]).catch(function (e) { fail("open " + a, e); });
            break;
        case "window":
            if (!address) {
                fail(a + " the window", "no window had the keyboard");
                return;
            }
            var call = a === "close" ? ["close", { address: address }]
                : a === "float" ? ["toggle_float", { address: address }]
                : ["fullscreen", { address: address, mode: "maximized" }];
            Bridge.call("Dispatch", call).catch(function (e) { fail(a + " the window", e); });
            break;
        }
    }
}
