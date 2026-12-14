import QtQuick
import Quickshell
import Quickshell.Io

// The lock and login screens' line to uqpad (the controller daemon): it listens for the
// on-screen keyboard's events (the X button's "toggle", a text field's "auto-show" and
// "auto-hide") and passes their verb on. It sends nothing but "watch": while the lock or the
// greeter is up, uqpad's d-pad and buttons arrive as plain arrow keys, Enter and Esc, which
// AuthKeys handles itself. No uqpad, no events: a timer and nothing more.
Item {
    id: pad

    signal osk(string verb)

    readonly property string path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/uq/uqpad.sock"
    property int tries: 0

    function feed(line) {
        var m;
        try {
            m = JSON.parse(line);
        } catch (e) {
            return;
        }
        if (m && m.ev === "osk" && typeof m["do"] === "string")
            pad.osk(m["do"]);
    }

    Socket {
        id: sock
        path: pad.path
        parser: SplitParser {
            onRead: data => pad.feed(data)
        }
        onConnectedChanged: {
            if (connected) {
                pad.tries = 0;
                sock.write('{"cmd":"watch"}\n');
                sock.flush();
            } else {
                retry.restart();
            }
        }
        onError: retry.restart()
    }
    Timer {
        id: retry
        interval: Math.min(30000, 1000 * Math.pow(2, Math.min(pad.tries, 5)))
        onTriggered: {
            pad.tries++;
            sock.connected = true;
        }
    }
    Component.onCompleted: sock.connected = true
}
