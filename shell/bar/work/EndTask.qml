// "End task" in a tab's menu: ends the window's app at once, for one that no longer answers. The
// first press asks, because anything unsaved is lost.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../islands"

ColumnLayout {
    id: end

    property string appName: ""
    property bool asking: false
    signal confirmed()

    spacing: 2

    MenuRow {
        id: first
        visible: !end.asking
        Layout.fillWidth: true
        text: "End task"
        onActivated: {
            end.asking = true;
            yes.forceActiveFocus();
        }
    }
    UqText {
        visible: end.asking
        Layout.fillWidth: true
        text: "End " + end.appName + " now? All its windows close and anything unsaved is lost."
        color: Theme.textMuted
        wrapMode: Text.WordWrap
    }
    RowLayout {
        visible: end.asking
        spacing: 2
        MenuRow {
            id: yes
            Layout.fillWidth: true
            text: "End it"
            danger: true
            onActivated: end.confirmed()
        }
        MenuRow {
            Layout.fillWidth: true
            text: "Keep it"
            onActivated: {
                end.asking = false;
                first.forceActiveFocus();
            }
        }
    }
}
