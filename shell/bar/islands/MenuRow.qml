import QtQuick
import Quickshell
import Quickshell.Widgets
import "../../core"

// One row of an island popup or the bar menu: a click, Enter or Space activates it; Up and
// Down move to the previous and next row (any focusable item in the popup). `text` is plain
// text (UqText); `detail` is shown muted on the right.
UqPick {
    id: root

    property string text: ""
    // An icon name: the row shows the icon instead of `text` (which still names it for screen
    // readers through Accessible.name).
    property string icon: ""
    property string detail: ""
    property bool danger: false
    // The current choice of its group: a solid row, with a ✓ where it has no detail.
    property bool chosen: false
    property alias textItem: label
    signal activated()

    implicitWidth: (icon !== "" ? glyph.implicitWidth : label.implicitWidth) + detailText.implicitWidth + Theme.gapIn * 4
    implicitHeight: Math.max(label.implicitHeight, detailText.implicitHeight) + Theme.gapIn * 2
    selected: chosen
    hovered: mouse.containsMouse
    activeFocusOnTab: true

    Accessible.role: Accessible.MenuItem
    Accessible.name: detail !== "" ? text + ", " + detail : text
    Accessible.checkable: chosen
    Accessible.checked: chosen
    Accessible.onPressAction: activated()

    Keys.onReturnPressed: activated()
    Keys.onEnterPressed: activated()
    Keys.onSpacePressed: activated()
    Keys.onUpPressed: nextItemInFocusChain(false).forceActiveFocus()
    Keys.onDownPressed: nextItemInFocusChain(true).forceActiveFocus()

    IconImage {
        id: glyph
        visible: root.icon !== ""
        anchors.centerIn: parent
        implicitSize: Theme.fontSize + 5
        source: root.icon !== "" ? Quickshell.iconPath(root.icon, true) : ""
    }
    UqText {
        id: label
        visible: root.icon === ""
        anchors.verticalCenter: parent.verticalCenter
        anchors.left: parent.left
        anchors.leftMargin: Theme.gapIn
        anchors.right: detailText.left
        anchors.rightMargin: Theme.gapIn
        text: root.text
        color: root.danger && !root.selected ? Theme.error : root.ink
    }
    UqText {
        id: detailText
        anchors.verticalCenter: parent.verticalCenter
        anchors.right: parent.right
        anchors.rightMargin: Theme.gapIn
        text: root.detail !== "" ? root.detail : (root.chosen ? "✓" : "")
        color: root.inkMuted
        visible: text !== ""
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: root.activated()
    }
}
