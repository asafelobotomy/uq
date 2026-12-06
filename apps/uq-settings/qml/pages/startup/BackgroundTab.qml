// Startup › Background: the apps that asked to keep running with no window open (Flatpak apps
// and apps that ask through the desktop portal), and whether each may. Turning one off stops it
// the next time it runs with no window, and it can no longer turn on its own start at login.
// Talks to BackgroundModel, never to uqd. App names come from desktop files and app ids from the
// apps, so both are shown through UqLabel (plain text) only.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    id: tab

    readonly property var snap: {
        try {
            return JSON.parse(bgModel.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var rows: tab.snap.apps || []
    readonly property bool idle: !bgModel.busy
    readonly property int allowed: tab.rows.filter(r => r.allowed === true).length

    BackgroundModel {
        id: bgModel
    }

    SettingsCard {
        title: "Apps running in the background"
        iconName: "preferences-system-startup"
        help: "Some apps keep running after you close their window, to sync, chat or play music. An app you turn off here is closed the next time it runs with no window, and can't set itself to start when you log in."
        wide: true

        SettingRow {
            settingId: "background-apps"
            iconName: "system-run"
            label: tab.snap.error !== undefined ? "Couldn't read which apps may" : tab.rows.length === 0 ? "No app has asked yet" : tab.allowed + " of " + tab.rows.length + " allowed"
            highlight: App.highlight
            Layout.fillWidth: true

            QQC2.Button {
                objectName: "backgroundRefresh"
                text: "Look again"
                icon.name: "view-refresh"
                enabled: tab.idle
                onClicked: bgModel.refresh()
            }
        }
        RuleMessage {
            negative: true
            closable: false
            lines: {
                const out = [];
                if (tab.snap.error !== undefined)
                    out.push("The list couldn't be read: " + String(tab.snap.error));
                if (bgModel.error !== "")
                    out.push("That wasn't done: " + bgModel.error);
                return out;
            }
            Layout.fillWidth: true
        }
        Kirigami.Separator {
            visible: tab.rows.length > 0
            Layout.fillWidth: true
        }
        UqLabel {
            visible: tab.snap.apps !== undefined && tab.rows.length === 0 && tab.snap.error === undefined
            text: "Apps are listed here once they ask to run in the background. Apps from Flatpak ask; most others don't need to."
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
        GridLayout {
            columns: tab.width > Kirigami.Units.gridUnit * 80 ? 2 : 1
            columnSpacing: Kirigami.Units.largeSpacing * 2
            rowSpacing: Kirigami.Units.smallSpacing
            uniformCellWidths: true
            Layout.fillWidth: true

            Repeater {
                model: tab.rows
                delegate: RowLayout {
                    id: appRow

                    required property var modelData
                    spacing: Kirigami.Units.largeSpacing
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    Accessible.role: Accessible.Grouping
                    Accessible.name: String(appRow.modelData.name)

                    Kirigami.Icon {
                        source: String(appRow.modelData.icon || "") !== "" ? String(appRow.modelData.icon) : "application-x-executable"
                        implicitWidth: Kirigami.Units.iconSizes.medium
                        implicitHeight: Kirigami.Units.iconSizes.medium
                        Accessible.ignored: true
                    }
                    ColumnLayout {
                        spacing: 0
                        Layout.fillWidth: true

                        UqLabel {
                            objectName: "backgroundName"
                            text: String(appRow.modelData.name)
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        UqLabel {
                            objectName: "backgroundStatus"
                            text: appRow.modelData.allowed === true ? "May run in the background" : "Closed when it has no window open"
                            elide: Text.ElideRight
                            opacity: 0.7
                            Layout.fillWidth: true
                        }
                    }
                    QQC2.Switch {
                        id: allowSwitch
                        objectName: "backgroundAllowed"
                        checked: appRow.modelData.allowed === true
                        enabled: tab.idle
                        Accessible.name: "Allow in the background"
                        Accessible.description: String(appRow.modelData.name)
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        QQC2.ToolTip.text: "Allow in the background"
                        onToggled: {
                            bgModel.setAllowed(String(appRow.modelData.id), allowSwitch.checked);
                            allowSwitch.checked = Qt.binding(() => appRow.modelData.allowed === true);
                        }
                    }
                }
            }
        }
    }
}
