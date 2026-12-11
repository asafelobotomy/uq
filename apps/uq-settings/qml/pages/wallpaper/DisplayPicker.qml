// The display row shared by the Wallpaper page's tabs: All displays and each screen as chips
// (a dot marks one with a wallpaper of its own), a button to drop the chosen one's own entry, and a
// note when it shows the All displays wallpaper.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

ColumnLayout {
    id: picker

    // Passed in from WallpaperPage.qml.
    property var wallPage
    property var wallModel
    /// The first tab's copy answers a search for "wallpaper display"; the others don't.
    property bool primary: true

    spacing: Kirigami.Units.smallSpacing
    Layout.fillWidth: true

    // The displays as chips: All displays, the connected screens, then saved ones that
    // aren't connected (dimmed). A dot marks a display with a wallpaper of its own.
    SettingRow {
        settingId: picker.primary ? "wallpaper-display" : ""
        highlight: App.highlight
        enabled: picker.wallPage.ready
        wideControls: true
        Layout.fillWidth: true

        RowLayout {
            id: displayBox
            objectName: "displayBox"
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Accessible.role: Accessible.Grouping
            Accessible.name: "Display"

            QQC2.ButtonGroup {
                id: displayGroup
            }
            Repeater {
                model: picker.wallPage.displays
                QQC2.Button {
                    // Same padding as ChoiceButton, so the text never touches the frame.
                    leftPadding: Kirigami.Units.largeSpacing * 1.5
                    rightPadding: Kirigami.Units.largeSpacing * 1.5
                    required property var modelData
                    objectName: "display-" + modelData.name
                    checkable: true
                    checked: picker.wallPage.selected === modelData.name
                    QQC2.ButtonGroup.group: displayGroup
                    opacity: modelData.connected ? 1 : 0.6
                    Accessible.name: modelData.title + (modelData.connected ? "" : ", not connected") + (modelData.own ? ", own wallpaper" : "")
                    QQC2.ToolTip.visible: hovered && (modelData.own || !modelData.connected)
                    QQC2.ToolTip.text: !modelData.connected ? "Not connected" : "Has its own wallpaper"
                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing
                        Kirigami.Icon {
                            source: modelData.name === "*" ? "view-grid" : "monitor"
                            implicitWidth: Kirigami.Units.iconSizes.small
                            implicitHeight: Kirigami.Units.iconSizes.small
                            Accessible.ignored: true
                        }
                        UqLabel {
                            text: modelData.title
                            font.bold: picker.wallPage.selected === modelData.name
                        }
                        Rectangle {
                            visible: modelData.own
                            implicitWidth: Kirigami.Units.smallSpacing * 2
                            implicitHeight: implicitWidth
                            radius: implicitWidth / 2
                            color: Kirigami.Theme.highlightColor
                        }
                    }
                    onClicked: {
                        picker.wallPage.selected = modelData.name;
                        checked = Qt.binding(() => picker.wallPage.selected === modelData.name);
                    }
                }
            }
            Item {
                Layout.fillWidth: true
            }
            QQC2.Button {
                // Same padding as ChoiceButton, so the text never touches the frame.
                leftPadding: Kirigami.Units.largeSpacing * 1.5
                rightPadding: Kirigami.Units.largeSpacing * 1.5
                objectName: "removeEntry"
                visible: picker.wallPage.hasOwn
                enabled: picker.wallPage.ready
                Accessible.name: picker.wallPage.selected === "*" ? "Remove the wallpaper" : "Use the All displays wallpaper"
                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing
                    Kirigami.Icon {
                        source: picker.wallPage.selected === "*" ? "edit-delete" : "edit-undo"
                        implicitWidth: Kirigami.Units.iconSizes.small
                        implicitHeight: Kirigami.Units.iconSizes.small
                        Accessible.ignored: true
                    }
                    UqLabel {
                        text: picker.wallPage.selected === "*" ? "Remove the wallpaper" : "Use the All displays wallpaper"
                    }
                }
                onClicked: picker.wallModel.clearEntry(picker.wallPage.selected)
            }
        }
    }
    RowLayout {
        visible: picker.wallPage.selected !== "*" && !picker.wallPage.hasOwn
        spacing: Kirigami.Units.smallSpacing
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
        Kirigami.Icon {
            source: "documentinfo"
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: Kirigami.Units.iconSizes.small
            Accessible.ignored: true
        }
        UqLabel {
            objectName: "inheritNote"
            text: picker.wallPage.outputs["*"] ? "Shows the All displays wallpaper. A change here gives it its own." : "No wallpaper of its own yet. A change here gives it one."
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
        }
    }
}
