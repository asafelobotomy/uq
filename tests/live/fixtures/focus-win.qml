// A window that says where the keyboard goes (scripts/focus-live.sh): its text field prints
// "<name>:<text>" as it changes, and so do the windows it opens. Run with
//   qml focus-win.qml -- <name> [confirm]
// Keys in the main window:
//   F5  a modal dialog ("<name>-modal"; Escape closes it)
//   F6  a second, non-modal window ("<name>-tool")
//   F7  a popup menu ("<name>-menu", an xdg_popup; Escape closes it)
//   F9  the modal dialog, 2.5 s later (a dialog an app opens by itself)
// With "confirm", closing the window asks first ("<name>-confirm": Return closes, Escape keeps).
import QtQuick
import QtQuick.Window

Window {
    id: main
    readonly property var args: Qt.application.arguments
    readonly property bool confirms: args[args.length - 1] === "confirm"
    readonly property string name: args[args.length - (confirms ? 2 : 1)]
    property bool sure: false
    width: 520
    height: 360
    visible: true
    title: name
    color: "#334455"
    onClosing: function (close) {
        if (main.confirms && !main.sure) {
            close.accepted = false;
            confirm.visible = true;
        }
    }

    component Field: TextInput {
        property string who
        x: 12; y: 12
        color: "white"
        font.pixelSize: 22
        focus: true
        onTextChanged: console.log(who + ":" + text)
    }
    component Child: Window {
        id: child
        signal returned()
        transientParent: main
        width: 320
        height: 130
        color: "#553333"
        onVisibleChanged: if (visible) childField.forceActiveFocus()
        Field {
            id: childField
            who: child.title
            Keys.onEscapePressed: child.visible = false
            Keys.onReturnPressed: child.returned()
        }
    }

    Field {
        who: main.name
        Keys.onPressed: function (ev) {
            if (ev.key === Qt.Key_F5) modal.visible = true;
            else if (ev.key === Qt.Key_F6) tool.visible = true;
            else if (ev.key === Qt.Key_F7) menu.visible = true;
            else if (ev.key === Qt.Key_F9) later.restart();
        }
    }
    Timer {
        id: later
        interval: 2500
        onTriggered: modal.visible = true
    }
    Child {
        id: modal
        title: main.name + "-modal"
        flags: Qt.Dialog
        modality: Qt.WindowModal
    }
    Child {
        id: tool
        title: main.name + "-tool"
        flags: Qt.Window
    }
    Child {
        id: menu
        title: main.name + "-menu"
        flags: Qt.Popup
        x: main.x + 40
        y: main.y + 60
    }
    Child {
        id: confirm
        title: main.name + "-confirm"
        flags: Qt.Dialog
        modality: Qt.WindowModal
        onReturned: {
            main.sure = true;
            main.close();
        }
    }
}
