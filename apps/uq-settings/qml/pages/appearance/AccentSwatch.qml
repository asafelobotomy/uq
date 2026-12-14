// One round colour to pick as the accent, ticked when it is the one in use; `more` makes it the
// "More colours…" button, which shows the picked colour when it isn't one of the presets.
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.AbstractButton {
    id: swatch

    /// `#rrggbb`, or "" for an empty "more" button.
    property string colour: ""
    property bool current: false
    property bool more: false
    signal picked(string colour)

    implicitWidth: Kirigami.Units.gridUnit * 2
    implicitHeight: Kirigami.Units.gridUnit * 2
    hoverEnabled: true
    Accessible.role: Accessible.Button
    Accessible.name: swatch.more ? "More colours" : "Accent " + swatch.colour
    QQC2.ToolTip.visible: swatch.hovered
    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
    QQC2.ToolTip.text: swatch.more ? "More colours…" : swatch.colour.toUpperCase()
    onClicked: swatch.picked(swatch.colour)

    contentItem: Item {}
    background: Rectangle {
        radius: width / 2
        color: swatch.colour !== "" ? swatch.colour : "transparent"
        border.width: swatch.current ? 3 : (swatch.hovered || swatch.visualFocus ? 2 : 1)
        border.color: swatch.current || swatch.visualFocus ? Kirigami.Theme.textColor : Kirigami.Theme.disabledTextColor
        Kirigami.Icon {
            anchors.centerIn: parent
            visible: swatch.more || swatch.current
            source: swatch.more && !swatch.current ? "color-picker" : "checkmark"
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: Kirigami.Units.iconSizes.small
            color: swatch.colour !== "" ? "white" : Kirigami.Theme.textColor
            Accessible.ignored: true
        }
    }
}
