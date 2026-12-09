pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../logic/usbguard.js" as G

// USB devices USBGuard blocked and nobody has answered for yet, for privacy/UsbPrompt.qml.
// Bindle's usbguard module lets wheel talk to the daemon; without USBGuard (or without that
// right) `usbguard watch` ends at once and is tried again every few minutes, so this costs
// nothing on systems that don't use it. Devices already blocked when the watch starts are
// listed too, so one plugged in before login still gets asked about.
Singleton {
    id: root

    property var pending: []
    readonly property var current: pending.length > 0 ? pending[0] : null
    readonly property int retryMs: 5 * 60 * 1000

    // "once", "always" or "keep" (leave it switched off) for the device at the front.
    function answer(id, how) {
        var argv = G.command(how, id);
        if (argv.length > 0)
            Quickshell.execDetached(argv);
        pending = G.drop(pending, id);
    }

    property var reader: G.watcher()
    property Process watch: Process {
        // Ends with the shell (setpriv --pdeathsig; see BridgeIo.qml).
        command: ["/usr/bin/setpriv", "--pdeathsig", "TERM", "--", "usbguard", "watch"]
        running: true
        stdout: SplitParser {
            onRead: line => {
                if (line.indexOf("[IPC] Connected") === 0) {
                    root.blocked.running = true;
                    return;
                }
                var ev = G.feed(root.reader, line);
                if (ev && ev.op === "ask")
                    root.pending = G.add(root.pending, ev.device);
                else if (ev && ev.op === "gone")
                    root.pending = G.drop(root.pending, ev.id);
            }
        }
        onRunningChanged: if (!running) root.retry.restart()
    }
    property Timer retry: Timer {
        interval: root.retryMs
        onTriggered: {
            root.reader = G.watcher();
            root.watch.running = true;
        }
    }
    property Process blocked: Process {
        command: ["usbguard", "list-devices", "--blocked"]
        stdout: StdioCollector {
            onStreamFinished: {
                var list = G.parseBlocked(text);
                var next = root.pending;
                for (var i = 0; i < list.length; i++)
                    next = G.add(next, list[i]);
                root.pending = next;
            }
        }
    }
}
