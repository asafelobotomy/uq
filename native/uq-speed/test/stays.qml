import QtQuick
import QtQuick.Window

// Hides instead of quitting, like an app that lives in the tray.
Window {
    id: win
    width: 400; height: 300; visible: true
    onClosing: close => { close.accepted = false; win.hide(); }
}
