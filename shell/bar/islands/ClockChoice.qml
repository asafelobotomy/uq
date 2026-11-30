pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../../core"

// The clock's 12-hour / 24-hour switch: two buttons, each showing the time now the way it would
// be drawn ("2:30 PM" and "14:30"), the one in use in the accent colour. A click, Enter or Space
// chooses (`chosen(true)` for 24-hour); Left and Right move between them.
RowLayout {
    id: choice

    property date date: new Date()
    property bool h24: true
    signal chosen(bool h24)

    spacing: Theme.gapIn

    Repeater {
        model: [{ h24: false, format: "h:mm AP", name: "12-hour clock" },
                { h24: true, format: "HH:mm", name: "24-hour clock" }]
        delegate: Rectangle {
            id: seg
            required property var modelData
            readonly property bool current: choice.h24 === modelData.h24
            objectName: modelData.h24 ? "clock24" : "clock12"
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            implicitHeight: segText.implicitHeight + Theme.gapIn * 2
            radius: Theme.radiusControl
            color: current ? Theme.accent : (segMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt)
            Behavior on color { ColorAnimation { duration: Motion.fast } }
            activeFocusOnTab: true
            border.color: Theme.accent
            border.width: activeFocus && !current ? Theme.borderWidth : 0
            Accessible.role: Accessible.RadioButton
            Accessible.checkable: true
            Accessible.checked: current
            Accessible.name: modelData.name
            Accessible.onPressAction: choice.chosen(seg.modelData.h24)
            Keys.onSpacePressed: choice.chosen(seg.modelData.h24)
            Keys.onReturnPressed: choice.chosen(seg.modelData.h24)
            Keys.onEnterPressed: choice.chosen(seg.modelData.h24)
            Keys.onLeftPressed: nextItemInFocusChain(false).forceActiveFocus()
            Keys.onRightPressed: nextItemInFocusChain(true).forceActiveFocus()

            UqText {
                id: segText
                anchors.centerIn: parent
                text: Qt.formatDateTime(choice.date, seg.modelData.format)
                color: seg.current ? Theme.accentText : Theme.text
                baseBold: seg.current
            }
            MouseArea {
                id: segMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: choice.chosen(seg.modelData.h24)
            }
        }
    }
}
