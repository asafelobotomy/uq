// Profiles' Automatic tab: the rules that turn a profile on by themselves, and hold notifications
// back, while a game is open, on the battery, with a screen connected or at set times. The first
// rule that applies wins; when it ends, what was on before comes back.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    id: tab

    // Passed in from ProfilesPage.qml.
    property var page
    property var pm
    property var ruleDialog

    readonly property var auto: tab.page.snap.auto || {}
    readonly property var rules: tab.auto.rules || []

    title: "Automatic"
    iconName: "chronometer"

    SettingsCard {
        title: "Turn on by itself"
        iconName: "chronometer"
        help: "A rule turns a profile on while something is true, and puts back what was on before when it ends. If you change the profile yourself meanwhile, your choice stays until the rule has ended."

        SettingRow {
            settingId: "profile-auto"
            iconName: "list-add"
            label: "Add a rule"
            highlight: App.highlight
            enabled: tab.page.ready
            Layout.fillWidth: true

            QQC2.Button {
                objectName: "newRule"
                text: "New rule…"
                icon.name: "list-add"
                enabled: tab.page.idle
                onClicked: tab.ruleDialog.start({})
            }
        }
        UqLabel {
            objectName: "noRules"
            text: "No rules yet. One could turn on a gaming profile while a game is open, or hold notifications back on weekdays until 17:00."
            visible: tab.page.ready && tab.rules.length === 0
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
    }

    SettingsCard {
        title: "Rules"
        iconName: "view-list-details"
        help: "When more than one applies, the one nearest the top is used."
        visible: tab.rules.length > 0

        Repeater {
            model: tab.rules
            delegate: AutoRuleRow {
                required property var modelData
                required property int index

                objectName: "autoRule"
                rule: modelData
                first: index === 0
                idle: tab.page.idle
                Layout.fillWidth: true
                onEdit: tab.ruleDialog.start(modelData)
                onMoveUp: tab.pm.moveRuleUp(modelData.id)
                onRemove: tab.pm.removeRule(modelData.id)
                onSwitched: on => tab.pm.setRuleOn(modelData.id, on)
            }
        }
    }
}
