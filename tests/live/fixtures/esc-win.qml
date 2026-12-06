// Windows for scripts/esc-live.sh: Esc on popup windows, and uQ's close button. Run with
//   qml esc-win.qml -- <name>
// Keys in the main window:
//   F5  a dialog that closes itself on Escape ("<name>-polite")
//   F6  a dialog that ignores Escape ("<name>-deaf")
//   F7  a second window that ignores Escape ("<name>-tool")
//   F8  a dialog whose open popup menu takes the first Escape ("<name>-menu-host")
// Every window logs "open <title>" and "closed <title>" as it comes and goes.
import QtQuick
import QtQuick.Window

Window {
    id: main
    readonly property var args: Qt.application.arguments
    readonly property string name: args[args.length - 1]
    width: 520
    height: 360
    visible: true
    title: name
    color: "#334455"

    component Child: Window {
        id: child
        property bool polite: false
        transientParent: main
        width: 360
        height: 200
        color: "#553333"
        onVisibleChanged: {
            console.log((visible ? "open " : "closed ") + title);
            if (visible)
                childKeys.forceActiveFocus();
        }
        Item {
            id: childKeys
            anchors.fill: parent
            focus: true
            Keys.onEscapePressed: if (child.polite) child.visible = false
        }
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onPressed: function (ev) {
            if (ev.key === Qt.Key_F5) polite.visible = true;
            else if (ev.key === Qt.Key_F6) deaf.visible = true;
            else if (ev.key === Qt.Key_F7) tool.visible = true;
            else if (ev.key === Qt.Key_F8) host.visible = true;
        }
    }
    Child {
        id: polite
        title: main.name + "-polite"
        flags: Qt.Dialog
        polite: true
    }
    Child {
        id: deaf
        title: main.name + "-deaf"
        flags: Qt.Dialog
    }
    Child {
        id: tool
        title: main.name + "-tool"
        flags: Qt.Window
    }
    Child {
        id: host
        title: main.name + "-menu-host"
        flags: Qt.Dialog
        polite: true
        onVisibleChanged: if (visible) menuTimer.restart()
        Timer {
            id: menuTimer
            interval: 400
            onTriggered: hostMenu.visible = true
        }
        // An xdg_popup on the dialog: Escape closes the menu only.
        Window {
            id: hostMenu
            transientParent: host
            flags: Qt.Popup
            width: 160
            height: 90
            x: host.x + 20
            y: host.y + 40
            color: "#335533"
            onVisibleChanged: {
                console.log((visible ? "open " : "closed ") + "menu");
                if (visible)
                    menuKeys.forceActiveFocus();
            }
            Item {
                id: menuKeys
                anchors.fill: parent
                focus: true
                Keys.onEscapePressed: hostMenu.visible = false
            }
        }
    }
}
