import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import Quickshell
import "../../core"
import "../islands"
import "../../logic/quickui.js" as U

// The body of a Status island dropdown: its controls (the same groups quick settings shows) in a
// column that scrolls when it is taller than most of the screen, and under them a row that opens
// the matching page of Settings. `dismissed` asks the island to close the dropdown.
Item {
    id: frame

    // "Sound settings…" and the Settings page it opens (`uqctl settings <page>`).
    property string settingsLabel: ""
    property string settingsPage: ""
    // Shown when the controls have nothing to show (no device of this kind).
    property string emptyText: ""
    default property alias content: col.data
    signal dismissed()

    readonly property int maxHeight: Math.round((Screen.height > 0 ? Screen.height : 1080) * 0.7)
    readonly property bool empty: {
        for (var i = 0; i < col.children.length; i++)
            if (col.children[i].visible)
                return false;
        return true;
    }

    function openSettings() {
        Quickshell.execDetached(U.settingsArgv(frame.settingsPage));
        frame.dismissed();
    }

    implicitWidth: 340
    implicitHeight: Math.min(maxHeight, all.implicitHeight)

    // The keyboard starts on the first control, as in every other island popup, so Up/Down,
    // Space and Tab work at once (the popup's own card held it, and keys did nothing until Tab).
    function focusFirst() {
        var n = frame.nextItemInFocusChain(true);
        for (var p = n; p; p = p.parent) {
            if (p === frame) {
                n.forceActiveFocus();
                return;
            }
        }
    }
    Component.onCompleted: Qt.callLater(frame.focusFirst)
    // Rows that come in a moment later (networks, VPNs, devices) sit above the Settings link: while
    // the keyboard still rests on the link where it was put at the start, it moves up to them.
    Timer {
        id: settle
        interval: 1500
        running: true
    }
    Connections {
        target: col
        function onImplicitHeightChanged() {
            if (settle.running && settingsRow.activeFocus)
                Qt.callLater(frame.focusFirst);
        }
    }

    // The keyboard moved to a control outside the visible part: bring it into view.
    Window.onActiveFocusItemChanged: scrollHint.reveal(Window.activeFocusItem)

    ScrollHint {
        id: scrollHint
        flick: flick
        z: 1
    }
    Flickable {
        id: flick
        anchors.fill: parent
        clip: contentHeight > height
        contentWidth: width
        contentHeight: all.implicitHeight
        boundsBehavior: Flickable.StopAtBounds

        ColumnLayout {
            id: all
            width: parent.width
            spacing: Theme.gapOut

            ColumnLayout {
                id: col
                Layout.fillWidth: true
                spacing: Theme.gapOut
            }
            UqText {
                visible: frame.empty && frame.emptyText !== ""
                Layout.fillWidth: true
                text: frame.emptyText
                color: Theme.textMuted
                wrapMode: Text.Wrap
            }
            MenuRow {
                id: settingsRow
                objectName: "dropSettings"
                visible: frame.settingsPage !== ""
                Layout.fillWidth: true
                text: frame.settingsLabel
                detail: "›"
                onActivated: frame.openSettings()
            }
        }
    }
}
