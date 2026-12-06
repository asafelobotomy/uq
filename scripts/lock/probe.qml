import QtQuick
import Quickshell

// A desktop app for scripts/lock/driver.py: it logs what its field holds ("probe:<text>"), so the
// driver can tell whether keys reached the desktop (session unlocked) or not (locked).
ShellRoot {
    FloatingWindow {
        title: "probe"
        implicitWidth: 400
        implicitHeight: 300
        color: "#202020"
        TextInput {
            anchors.fill: parent
            focus: true
            color: "white"
            onTextChanged: console.log("probe:" + text)
        }
    }
}
