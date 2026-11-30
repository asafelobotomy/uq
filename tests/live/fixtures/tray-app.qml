import QtQuick
import Qt.labs.platform

// A tray icon (a StatusNotifierItem) with a menu, for scripts/popups-live.sh: run with
// `qml6 tray-app.qml -- NAME ICON_FILE`. It prints "TRAYACT NAME" when it is activated,
// "TRAYMENU NAME" when its menu's first row is chosen, "TRAYCHECK NAME true|false" when its
// check box row is, and "TRAYSUB NAME" for the row inside its submenu. No window. The menu has
// one of everything uQ's tray dropdown draws: an access key ("&Open"), a line, a check box, a
// row that is off, a submenu.
QtObject {
    id: app
    readonly property var args: Qt.application.arguments
    readonly property string name: args[args.length - 2]

    property SystemTrayIcon icon: SystemTrayIcon {
        visible: true
        icon.source: "file://" + app.args[app.args.length - 1]
        tooltip: "Tray " + app.name
        menu: Menu {
            MenuItem {
                text: "&Open " + app.name
                onTriggered: console.log("TRAYMENU " + app.name)
            }
            MenuSeparator {}
            MenuItem {
                text: "Start with the &desktop"
                checkable: true
                checked: true
                onTriggered: console.log("TRAYCHECK " + app.name + " " + checked)
            }
            MenuItem {
                text: "Sync now"
                enabled: false
            }
            Menu {
                title: "More"
                MenuItem {
                    text: "About " + app.name
                    onTriggered: console.log("TRAYSUB " + app.name)
                }
            }
            MenuSeparator {}
            MenuItem {
                text: "Quit"
                onTriggered: Qt.quit()
            }
        }
        onActivated: function (reason) {
            console.log("TRAYACT " + app.name + " " + reason);
        }
    }
}
