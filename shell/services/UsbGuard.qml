pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../logic/usbguard.js" as G

// USB devices USBGuard blocked and nobody has answered for yet, for privacy/UsbPrompt.qml.
// Bindle's usbguard module lets wheel talk to the daemon. Nothing is started unless USBGuard is
// installed (its unit file is there); without the right to talk to it, `usbguard watch` ends at
// once and is tried again every few minutes. UQ_USBGUARD names another usbguard (tests). Devices already blocked when the watch starts are
// listed too, so one plugged in before login still gets asked about.
Singleton {
    id: root

    property var pending: []
    readonly property var current: pending.length > 0 ? pending[0] : null
    readonly property int retryMs: 5 * 60 * 1000
    readonly property string stub: Quickshell.env("UQ_USBGUARD") || ""
    readonly property string bin: stub !== "" ? stub : "/usr/bin/usbguard"
    property bool installed: stub !== ""

    // "once", "always" or "keep" (leave it switched off) for the device at the front.
    function answer(id, how) {
        var argv = G.command(how, id);
        if (argv.length > 0) {
            argv[0] = root.bin;
            Quickshell.execDetached(argv);
        }
        pending = G.drop(pending, id);
    }

    property var reader: G.watcher()
    property Process watch: Process {
        // Ends with the shell (setpriv --pdeathsig; see BridgeIo.qml).
        command: ["/usr/bin/setpriv", "--pdeathsig", "TERM", "--", root.bin, "watch"]
        running: root.installed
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
            root.watch.running = root.installed;
        }
    }
    // A small file that is there exactly when the usbguard package is (no process to find out).
    property FileView unit: FileView {
        path: root.stub === "" ? "/usr/lib/systemd/system/usbguard.service" : ""
        printErrors: false
        onLoaded: root.installed = true
    }
    property Process blocked: Process {
        command: [root.bin, "list-devices", "--blocked"]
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
