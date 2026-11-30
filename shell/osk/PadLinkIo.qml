import QtQuick
import Quickshell
import Quickshell.Io

// The socket behind PadLink. uqpad starts with the session beside the shell, so the first tries
// come quickly and later ones slow down (a session without uqpad costs a timer, nothing more).
Item {
    id: io

    readonly property string path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/uq/uqpad.sock"
    property int tries: 0

    Socket {
        id: sock
        path: io.path
        parser: SplitParser {
            onRead: data => PadLink.feed(data)
        }
        onConnectedChanged: {
            if (connected) {
                io.tries = 0;
                PadLink.writer = line => {
                    sock.write(line + "\n");
                    sock.flush();
                };
                PadLink.linkUp();
            } else {
                PadLink.linkDown();
                retry.restart();
            }
        }
        onError: retry.restart()
    }
    Timer {
        id: retry
        interval: Math.min(30000, 500 * Math.pow(2, Math.min(io.tries, 6)))
        onTriggered: {
            io.tries++;
            sock.connected = true;
        }
    }
    Component.onCompleted: sock.connected = true
}
