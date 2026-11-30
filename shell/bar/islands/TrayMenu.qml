pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../../core"
import "../../logic/net.js" as Net
import "../../logic/tray.js" as Tray

// An app's tray menu, drawn by uQ in an island popup (the app only supplies the entries):
// rows with their tick or dot, icon and label, lines between groups, and submenus that open in
// place with a "Back" row. A click, Enter or Space chooses a row; Up and Down move; Right opens
// a submenu and Left goes back. Everything an app sends (labels, the title) is untrusted and
// only reaches UqText; icons only come from the icon provider or an absolute file path.
ColumnLayout {
    id: menu

    // The tray item's menu (a QsMenuHandle) and the app's name, shown above it.
    property var handle: null
    property string title: ""
    // The submenus opened so far, outermost first: one opener each ({menu: a QsMenuEntry}). The
    // openers above the one shown stay, because a menu an opener lets go of drops its rows.
    property var trail: []
    readonly property var shown: trail.length > 0 ? trail[trail.length - 1] : opener
    // The rows shown: read from the opener's model after it changes (a binding on it loops,
    // because the first read of a menu's rows is what asks the app for them).
    property var rowModel: null
    property var entries: []
    readonly property bool hasMarks: Tray.menuHasMarks(entries)
    // Asks the owner to close the popup (a row was chosen).
    signal dismissed()

    spacing: 2
    width: Theme.fontSize * 20

    function enter(entry) {
        trail = trail.concat([level.createObject(menu, { menu: entry })]);
        Qt.callLater(menu.focusFirst);
    }
    function back() {
        if (trail.length === 0)
            return;
        var last = trail[trail.length - 1];
        trail = trail.slice(0, trail.length - 1);
        last.destroy();
        Qt.callLater(menu.focusFirst);
    }
    function choose(entry) {
        if (!entry || entry.isSeparator || !entry.enabled)
            return;
        if (entry.hasChildren) {
            enter(entry);
            return;
        }
        entry.triggered();
        menu.dismissed();
    }
    // The keyboard starts on the first row that can be chosen (in a submenu with none, on Back).
    function focusFirst() {
        for (var i = 0; i < rows.count; i++) {
            var r = rows.itemAt(i);
            if (r && r.can) {
                r.forceActiveFocus();
                return;
            }
        }
        if (backRow.visible)
            backRow.forceActiveFocus();
    }

    function sync() {
        rowModel = shown.children;
        entries = rowModel ? rowModel.values : [];
    }

    onShownChanged: Qt.callLater(menu.sync)
    onEntriesChanged: Qt.callLater(menu.focusFirst)
    Component.onCompleted: Qt.callLater(menu.sync)
    Connections {
        target: menu.shown
        function onChildrenChanged() { Qt.callLater(menu.sync); }
    }
    Connections {
        target: menu.rowModel
        function onValuesChanged() { Qt.callLater(menu.sync); }
    }
    Keys.onLeftPressed: menu.back()

    QsMenuOpener {
        id: opener
        menu: menu.handle
    }
    Component {
        id: level
        QsMenuOpener {}
    }

    UqText {
        visible: menu.title !== "" && menu.trail.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: Theme.gapIn
        Layout.bottomMargin: Theme.gapIn
        text: menu.title
        color: Theme.textMuted
        baseBold: true
        maximumLineCount: 1
    }
    MenuRow {
        id: backRow
        objectName: "trayMenuBack"
        visible: menu.trail.length > 0
        Layout.fillWidth: true
        text: "‹  " + (visible ? Tray.menuLabel(menu.trail[menu.trail.length - 1].menu.text) : "")
        onActivated: menu.back()
    }
    UqText {
        visible: menu.entries.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: Theme.gapIn
        text: "This app's menu is empty."
        color: Theme.textMuted
    }

    Repeater {
        id: rows
        model: menu.entries
        delegate: Rectangle {
            id: row
            required property var modelData
            readonly property bool sep: modelData.isSeparator
            readonly property bool can: !sep && modelData.enabled
            readonly property string mark: Tray.menuMark(modelData.buttonType, modelData.checkState)
            readonly property string iconSource: Net.safeIconSource(modelData.icon, "")
            readonly property bool lit: can && (mouse.containsMouse || activeFocus)

            objectName: sep ? "trayMenuLine" : "trayMenuRow"
            Layout.fillWidth: true
            implicitHeight: sep ? Theme.gapIn + 1 : label.implicitHeight + Theme.gapIn * 2
            radius: Theme.radiusControl
            color: lit ? Theme.surfaceAlt : "transparent"
            Behavior on color { ColorAnimation { duration: Motion.fast } }
            border.color: activeFocus ? Theme.accent : "transparent"
            border.width: activeFocus ? Theme.borderWidth : 0
            activeFocusOnTab: can
            opacity: sep || can ? 1 : 0.45

            Accessible.role: sep ? Accessible.Separator : Accessible.MenuItem
            Accessible.name: sep ? "" : label.text + (mark !== "" ? ", on" : "")
                + (modelData.hasChildren ? ", submenu" : "")
            Accessible.onPressAction: menu.choose(row.modelData)

            Keys.onReturnPressed: menu.choose(row.modelData)
            Keys.onEnterPressed: menu.choose(row.modelData)
            Keys.onSpacePressed: menu.choose(row.modelData)
            Keys.onRightPressed: if (row.modelData.hasChildren) menu.choose(row.modelData)
            Keys.onUpPressed: nextItemInFocusChain(false).forceActiveFocus()
            Keys.onDownPressed: nextItemInFocusChain(true).forceActiveFocus()

            Rectangle {
                visible: row.sep
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: Theme.gapIn
                height: 1
                color: Theme.border
            }
            RowLayout {
                visible: !row.sep
                anchors.fill: parent
                anchors.leftMargin: Theme.gapIn
                anchors.rightMargin: Theme.gapIn
                spacing: Theme.gapIn
                UqText {
                    visible: menu.hasMarks
                    Layout.preferredWidth: Theme.fontSize
                    horizontalAlignment: Text.AlignHCenter
                    text: row.mark
                    color: Theme.accent
                }
                IconImage {
                    visible: row.iconSource !== ""
                    implicitSize: Theme.fontSize + 3
                    Layout.preferredWidth: Theme.fontSize + 3
                    Layout.preferredHeight: Theme.fontSize + 3
                    source: row.iconSource
                }
                UqText {
                    id: label
                    Layout.fillWidth: true
                    maximumLineCount: 1
                    text: Tray.menuLabel(row.modelData.text)
                }
                UqText {
                    visible: row.modelData.hasChildren
                    text: "›"
                    color: Theme.textMuted
                }
            }
            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                enabled: row.can
                onClicked: menu.choose(row.modelData)
            }
        }
    }
}
