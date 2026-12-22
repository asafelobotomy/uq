pragma ComponentBehavior: Bound
// The results: each section's heading and rows, scrolled past maxListHeight.
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Widgets
import "../../core"
import "../../logic/launcher.js" as L
import "../../logic/rank.js" as Rank
import "../../logic/commands.js" as Commands
import "../../logic/quickui.js" as QuickUi
import "../../logic/shellprefs.js" as ShellPrefs
import "../../logic/failure.js" as F
import "../../logic/lookhome.js" as H
import "../../logic/panels.js" as Panels

Flickable {
    id: flick
    // Passed in from LookSeeDo.qml.
    property var actionMenu
    property var root

    Layout.fillWidth: true
    Layout.preferredHeight: Math.min(results.implicitHeight, root.maxListHeight)
    // Recents and the picker show with an empty field; once there is text the
    // list is the search's, and a `>` command has the terminal instead.
    visible: root.sections.length > 0 && !root.runMode && !root.dockStrip
             && !(root.query.trim() !== "" && root.searched === "" && root.pinSlot < 0)
    contentHeight: results.implicitHeight
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    function ensureVisible(item) {
        var p = item.mapToItem(results, 0, 0);
        if (p.y < contentY)
            contentY = p.y;
        else if (p.y + item.height > contentY + height)
            contentY = p.y + item.height - height;
    }

    ScrollHint {
        id: bar
        parent: flick
        flick: flick
    }
    Column {
        id: results
        width: flick.width - bar.room
        spacing: 2

        Repeater {
            model: root.sections
            delegate: Column {
                id: sec
                required property var modelData
                required property int index
                // The panel this group gets beside (or instead of) its rows (panels.js).
                readonly property string kind: Panels.kind(modelData.provider, root.searched)
                readonly property bool firstOfKind: {
                    for (var i = 0; i < sec.index; i++)
                        if (Panels.kind(root.sections[i].provider, root.searched) === sec.kind)
                            return false;
                    return true;
                }
                width: results.width
                spacing: 2

                UqText {
                    width: parent.width
                    visible: text !== ""
                    leftPadding: Theme.gapIn
                    topPadding: sec.index > 0 ? Theme.gapIn : 0
                    text: sec.kind === "calc" ? "" : (sec.modelData.top ? "Top hit" : sec.modelData.providerName)
                    color: Theme.textMuted
                    font.pixelSize: Math.max(1, Theme.fontSize - 1)
                }

                // Maths: the calculator, in place of its row.
                Loader {
                    active: sec.kind === "calc"
                    visible: active
                    width: results.width
                    sourceComponent: CalcPanel {
                        root: flick.root
                        keys: flick.root.calcKeys
                        item: sec.modelData.items[0]
                        selected: flick.root.selection.group === sec.index
                    }
                }
                // A typed path: its steps, over the first group of path rows.
                Loader {
                    active: sec.kind === "path" && sec.firstOfKind
                    visible: active
                    width: results.width
                    sourceComponent: PathCrumbs { root: flick.root; field: flick.root.searchField }
                }
                // Emoji: a grid of tiles, in place of rows.
                Loader {
                    active: sec.kind === "emoji"
                    visible: active
                    width: results.width
                    sourceComponent: EmojiGrid { root: flick.root; section: sec.modelData; group: sec.index }
                }

                Repeater {
                    model: sec.kind === "calc" || sec.kind === "emoji" ? [] : sec.modelData.items
                    delegate: UqPick {
                        id: row
                        required property var modelData
                        required property int index
                        readonly property bool isApp: sec.modelData.provider === "apps"
                        // `sec` is null while its section is being taken down.
                        selected: sec !== null && root.selection.group === sec.index
                            && root.selection.index === index
                        width: results.width
                        height: root.rowHeight
                        hovered: rowMouse.containsMouse
                        Accessible.role: Accessible.ListItem
                        Accessible.name: isApp ? String(modelData.name || "")
                            : String(modelData.title || "")
                        onSelectedChanged: if (selected) flick.ensureVisible(row)

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: Theme.gapIn
                            anchors.rightMargin: Theme.gapIn
                            spacing: Theme.gapIn * 2

                            IconImage {
                                Layout.preferredWidth: root.iconSize
                                Layout.preferredHeight: root.iconSize
                                implicitSize: root.iconSize
                                backer.sourceSize.width: root.iconSize * root.dpr
                                backer.sourceSize.height: root.iconSize * root.dpr
                                source: root.iconSource(row.modelData.icon)
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                UqText {
                                    Layout.fillWidth: true
                                    text: String((row.isApp ? row.modelData.name
                                                            : row.modelData.title) || "")
                                                            color: row.ink
                                }
                                UqText {
                                    Layout.fillWidth: true
                                    visible: text !== ""
                                    text: String((row.isApp ? row.modelData.comment
                                                            : row.modelData.subtitle) || "")
                                    color: row.inkMuted
                                    font.pixelSize: Math.max(1, Theme.fontSize - 1)
                                }
                            }
                            // The top hit names where it came from; other rows sit
                            // under their group's heading.
                            UqText {
                                visible: sec.modelData.top === true
                                Layout.maximumWidth: root.width * 0.3
                                text: String(sec.modelData.providerName || "")
                                color: row.inkMuted
                                font.pixelSize: Math.max(1, Theme.fontSize - 1)
                            }
                        }
                        MouseArea {
                            id: rowMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            acceptedButtons: Qt.LeftButton | Qt.RightButton
                            onClicked: function (mouse) {
                                if (mouse.button === Qt.RightButton) {
                                    // The app's menu: Open, its actions, favourites, Uninstall….
                                    if (row.isApp && sec.modelData.pick !== true && row.modelData.id) {
                                        actionMenu.openSlot = { group: sec.index, index: row.index };
                                        actionMenu.openAt(row, mouse.x, mouse.y, row.modelData);
                                    }
                                } else {
                                    root.activateClicked(sec.index, row.index);
                                }
                            }
                        }
                    }
                }
                // A web address: open it, or copy it.
                Loader {
                    active: sec.kind === "web" && sec.firstOfKind
                    visible: active
                    width: results.width
                    sourceComponent: WebActions { root: flick.root; item: sec.modelData.items[0]; group: sec.index }
                }
            }
        }
    }
}
