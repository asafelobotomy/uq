// Appearance's Import and export tab: theme files in and out.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    // Passed in from AppearancePage.qml.
    property var exportDialog
    property var importDialog
    property var page
    property var tm
    // Read by AppearancePage.qml's import and export dialogs.
    property alias importLookChecked: importLookBox.checked
    property alias exportLookChecked: exportLookBox.checked

    title: "Import and export"
    iconName: "document-export"

    SettingsCard {
        title: "Make a theme"
        iconName: "list-add"

        SettingRow {
            settingId: "theme-new"
            iconName: "document-new"
            label: "New theme from this one"
            help: "Starts from the colours of the theme in use."
            highlight: App.highlight
            enabled: page.idle
            Layout.fillWidth: true
            QQC2.Button {
                text: "New…"
                icon.name: "list-add"
                Accessible.name: "New theme from this one"
                onClicked: {
                    page.editorWanted = true;
                    tm.openEditor(page.snap.theme || "", false);
                }
            }
        }
        SettingRow {
            settingId: "theme-save-look"
            iconName: "document-save-as"
            label: "Save my look as a theme"
            help: "Makes a theme of your own from what you see now: the theme's colours with your accent, fonts, cursor, icons and corners, and the window gaps and effects. Share it or switch back to it any time."
            highlight: App.highlight
            enabled: page.idle
            Layout.fillWidth: true
            QQC2.Button {
                objectName: "saveLookButton"
                text: "Save…"
                icon.name: "document-save-as"
                Accessible.name: "Save my look as a theme"
                onClicked: saveLook.open()
            }
        }
    }

    Kirigami.PromptDialog {
        id: saveLook
        objectName: "saveLookDialog"
        title: "Save my look as a theme"
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: [
            Kirigami.Action {
                text: "Save"
                icon.name: "document-save"
                enabled: lookName.text.trim() !== "" && page.idle
                onTriggered: {
                    tm.saveLook(lookName.text.trim(), (page.tokens.colors && page.tokens.colors.accent) || "");
                    saveLook.close();
                }
            }
        ]
        onOpened: {
            lookName.text = page.currentThemeName !== "" ? "My " + page.currentThemeName : "My look";
            lookName.selectAll();
            lookName.forceActiveFocus();
        }
        ColumnLayout {
            UqLabel {
                text: "Name"
                Layout.fillWidth: true
            }
            QQC2.TextField {
                id: lookName
                objectName: "saveLookName"
                maximumLength: 64
                Accessible.name: "Name of the theme"
                Layout.fillWidth: true
                Layout.preferredWidth: Kirigami.Units.gridUnit * 20
                onAccepted: if (text.trim() !== "") saveLook.customFooterActions[0].trigger()
            }
        }
    }
    SettingsCard {
        title: "Share themes"
        iconName: "document-share"

        SettingRow {
            settingId: "theme-import"
            iconName: "document-import"
            label: "Import a theme"
            highlight: App.highlight
            enabled: page.idle
            Layout.fillWidth: true
            QQC2.CheckBox {
                id: importLookBox
                text: "With its window look"
                Accessible.name: "Also use its window gaps, corners and effects"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.text: "Also use its window gaps, corners and effects"
            }
            QQC2.Button {
                text: "Import…"
                icon.name: "document-import"
                onClicked: importDialog.open()
            }
        }
        SettingRow {
            settingId: "theme-export"
            iconName: "document-export"
            label: "Export the theme in use"
            highlight: App.highlight
            enabled: page.idle
            Layout.fillWidth: true
            UqLabel {
                objectName: "exportsWhich"
                text: page.currentThemeName
                elide: Text.ElideRight
                opacity: 0.7
                Layout.maximumWidth: Kirigami.Units.gridUnit * 8
            }
            QQC2.CheckBox {
                id: exportLookBox
                text: "With the window look"
                Accessible.name: "Include window gaps, corners and effects"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.text: "Include window gaps, corners and effects"
            }
            QQC2.Button {
                text: "Export…"
                icon.name: "document-export"
                onClicked: {
                    exportDialog.themeId = page.snap.theme || "";
                    exportDialog.open();
                }
            }
        }
    }
}
