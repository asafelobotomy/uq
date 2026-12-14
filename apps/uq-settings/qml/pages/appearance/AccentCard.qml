// Appearance › Theme › Accent colour: the theme's own accent, the liveliest colour of the
// wallpaper on the main screen, or a colour picked here. uqd makes any of them easy to read on
// the theme before using it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    // Passed in from ThemeTab.qml.
    property var page

    /// "theme", "wallpaper" or "#rrggbb".
    readonly property string choice: String(page.appearance.accent || "theme")
    readonly property bool picked: card.choice.startsWith("#")
    /// The accent on screen now, from the rendered theme.
    readonly property string shown: (page.tokens.colors && page.tokens.colors.accent) || ""
    /// Colours to pick from at a click; More colours… opens the full picker.
    readonly property var presets: ["#3584e4", "#2190a4", "#3a944a", "#c88800", "#ed5b00", "#e62d42", "#d56199", "#9141ac", "#6f8396"]

    title: "Accent colour"
    iconName: "preferences-desktop-color"

    SettingRow {
        settingId: "accent"
        iconName: "color-picker"
        label: "Accent colour"
        help: "The colour of selections, switches, links and the focused window's border, in uQ and in other apps. From wallpaper takes the liveliest colour of the wallpaper on your main screen and changes with it. uQ lightens or darkens any accent until it is easy to read on the theme."
        highlight: App.highlight
        enabled: page.ready
        Layout.fillWidth: true
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            QQC2.ButtonGroup {
                id: modeGroup
            }
            ChoiceButton {
                objectName: "accentTheme"
                label: "Theme's own"
                checkable: true
                checked: card.choice === "theme"
                QQC2.ButtonGroup.group: modeGroup
                onClicked: page.field("accent", "theme")
            }
            ChoiceButton {
                objectName: "accentWallpaper"
                label: "From wallpaper"
                iconName: "preferences-desktop-wallpaper"
                checkable: true
                checked: card.choice === "wallpaper"
                QQC2.ButtonGroup.group: modeGroup
                onClicked: page.field("accent", "wallpaper")
            }
            ChoiceButton {
                objectName: "accentPick"
                label: "Pick a colour"
                checkable: true
                checked: card.picked
                QQC2.ButtonGroup.group: modeGroup
                onClicked: page.field("accent", card.picked ? card.choice : (card.shown || card.presets[0]))
            }
        }
    }
    SettingRow {
        settingId: "accent-colour"
        iconName: "color-management"
        label: "Colour"
        visible: card.picked
        highlight: App.highlight
        enabled: page.ready
        Layout.fillWidth: true
        Flow {
            objectName: "accentSwatches"
            spacing: Kirigami.Units.smallSpacing
            Layout.maximumWidth: Kirigami.Units.gridUnit * 22
            Repeater {
                model: card.presets
                AccentSwatch {
                    required property string modelData
                    colour: modelData
                    current: card.choice.toLowerCase() === modelData
                    onPicked: c => page.field("accent", c)
                }
            }
            AccentSwatch {
                objectName: "accentCustom"
                colour: card.picked && card.presets.indexOf(card.choice.toLowerCase()) < 0 ? card.choice : ""
                current: colour !== ""
                more: true
                onPicked: colourDialog.open()
            }
        }
    }
    SettingRow {
        settingId: "accent-now"
        iconName: "view-preview"
        label: card.choice === "wallpaper" ? "From your wallpaper now" : "In use now"
        highlight: App.highlight
        Layout.fillWidth: true
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            Rectangle {
                objectName: "accentShown"
                implicitWidth: Kirigami.Units.gridUnit * 4
                implicitHeight: Kirigami.Units.gridUnit * 1.5
                radius: Kirigami.Units.cornerRadius
                color: card.shown || "transparent"
                border.color: Kirigami.Theme.disabledTextColor
                Accessible.role: Accessible.Graphic
                Accessible.name: "Accent in use"
                UqLabel {
                    anchors.centerIn: parent
                    text: "Aa"
                    font.bold: true
                    color: (page.tokens.colors && page.tokens.colors.accent_text) || Kirigami.Theme.textColor
                }
            }
            UqLabel {
                text: card.shown.toUpperCase()
                font.family: Kirigami.Theme.fixedWidthFont.family
                opacity: 0.7
            }
        }
    }

    ColorDialog {
        id: colourDialog
        title: "Pick an accent colour"
        selectedColor: card.shown || card.presets[0]
        onAccepted: page.field("accent", String(selectedColor).slice(0, 7))
    }
}
