// A row of a QQC2.Menu with uQ's one look for a choice (UqPick): seen through under the pointer
// or the keyboard, solid when it is the `current` choice of its menu. The label is a UqLabel
// (plain text); set `text` to a string literal and, if wanted, `icon.name`.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

QQC2.MenuItem {
    id: item

    // The choice in effect, for a menu that picks one of several.
    property bool current: false

    Accessible.name: text
    background: UqPick {
        implicitHeight: Kirigami.Units.gridUnit * 1.6
        selected: item.current
        hovered: item.enabled && (item.highlighted || item.hovered)
        focused: item.visualFocus
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.smallSpacing
        opacity: item.enabled ? 1 : 0.5
        Kirigami.Icon {
            visible: item.icon.name !== ""
            source: item.icon.name
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: Kirigami.Units.iconSizes.small
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Accessible.ignored: true
        }
        UqLabel {
            text: item.text
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
            highlighted: item.current
            Layout.fillWidth: true
            Layout.leftMargin: item.icon.name !== "" ? 0 : Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            Accessible.ignored: true
        }
    }
}
