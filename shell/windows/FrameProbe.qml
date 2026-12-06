import QtQuick
import Quickshell
import Quickshell.Io
import "../logic/closebtn.js" as CloseBtn

// Whether each program draws its own close button (logic/closebtn.js), read once per process
// from its loaded libraries and program file. `own` maps pid -> true/false; a pid not in it yet
// is being read. A process that can't be read (another user's, or sandboxed: a Flatpak app) is
// taken to draw its own, so uQ never puts a second button on it.
Scope {
    id: probe

    property var own: ({})
    property var queue: []
    property var asked: ({})

    function want(pid, cls) {
        if (!(pid > 0) || probe.asked[pid])
            return;
        probe.asked[pid] = cls || "";
        probe.queue.push(pid);
        probe.next();
    }
    // Forget processes that have no window any more (pids are reused).
    function keepOnly(pids) {
        var o = {}, a = {}, changed = false;
        for (var p in probe.own) {
            if (pids[p])
                o[p] = probe.own[p];
            else
                changed = true;
        }
        for (var q in probe.asked)
            if (pids[q])
                a[q] = probe.asked[q];
        probe.asked = a;
        if (changed)
            probe.own = o;
    }
    function next() {
        if (reader.running || !reader.read || probe.queue.length === 0)
            return;
        reader.read = false;
        reader.pid = probe.queue.shift();
        reader.running = true;
    }

    Process {
        id: reader
        property int pid: 0
        // Its output was taken in: the next process may be read (exit and output can come in
        // either order).
        property bool read: true
        // The first library that tells (grep stops there), then the program file.
        command: ["sh", "-c",
            "grep -m1 -oE 'libgtk-[34]\\.so|libadwaita-1\\.so|libxul\\.so|libcef\\.so|libelectron' /proc/$1/maps 2>/dev/null; "
            + "printf 'EXE %s\\n' \"$(readlink /proc/$1/exe 2>/dev/null)\"; "
            + "test -r /proc/$1/maps && head -c1 /proc/$1/maps >/dev/null 2>&1 && echo READ",
            "sh", String(pid)]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.split("\n"), exe = "", libs = "", read = false;
                for (var i = 0; i < lines.length; i++) {
                    if (lines[i].indexOf("EXE ") === 0)
                        exe = lines[i].slice(4);
                    else if (lines[i] === "READ")
                        read = true;
                    else
                        libs += lines[i] + "\n";
                }
                var o = Object.assign({}, probe.own);
                o[reader.pid] = !read || exe === ""
                    || CloseBtn.ownButton(libs, exe, probe.asked[reader.pid]);
                probe.own = o;
                reader.read = true;
                Qt.callLater(probe.next);
            }
        }
        onExited: Qt.callLater(probe.next)
    }
}
