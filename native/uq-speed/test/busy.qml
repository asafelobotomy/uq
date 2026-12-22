import QtQuick
import QtQuick.Window

// A timer far too fast for an idle window, as kyko's was (250 a second).
Window {
    width: 400; height: 300; visible: true
    Timer { interval: 4; repeat: true; running: true }
}
