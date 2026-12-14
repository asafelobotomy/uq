pragma ComponentBehavior: Bound
// A `:` search's emoji as a grid of big tiles instead of rows: the arrow keys move through it,
// Enter copies the one chosen, and its name shows in the hint line.
import QtQuick
import "../../core"
import "../../logic/panels.js" as Panels

Flow {
    id: grid
    // Passed in: the look=see>do_ window and this group's place in its sections.
    property var root
    property var section
    property int group: -1

    readonly property int tile: 44
    readonly property string emojiFont: "Noto Color Emoji"
    objectName: "lookseedoEmoji"
    spacing: 0
    // How many tiles a line holds, for Up and Down.
    readonly property int cols: Panels.columns(width, tile)
    onColsChanged: root.emojiColumns = cols

    Repeater {
        model: grid.section ? grid.section.items : []
        delegate: UqPick {
            id: t
            required property var modelData
            required property int index
            width: grid.tile
            height: grid.tile
            selected: grid.root.selection.group === grid.group && grid.root.selection.index === index
            hovered: tileMouse.containsMouse
            Accessible.role: Accessible.ListItem
            Accessible.name: String(modelData.subtitle || modelData.title || "")
            UqText {
                anchors.centerIn: parent
                // The emoji themselves, in colour: never uQ's text font or its theme colour
                // (noto-fonts-emoji is one of uQ's dependencies).
                baseFamily: grid.emojiFont
                text: String(t.modelData.title || "")
                font.pixelSize: Math.round(grid.tile * 0.55)
            }
            MouseArea {
                id: tileMouse
                anchors.fill: parent
                hoverEnabled: true
                onEntered: grid.root.selection = { group: grid.group, index: t.index }
                onClicked: grid.root.activateClicked(grid.group, t.index)
            }
        }
    }
}
