// Appearance › Theme › Light or dark: the theme light means (day) and the theme dark means
// (night). With one picked, the light/dark switch, quick settings and the schedule change theme
// as well; "The theme in use" keeps whichever theme is on.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

ColumnLayout {
    id: rows

    // Passed in from ThemeTab.qml.
    property var page

    /// "The theme in use" first, then every theme by name.
    readonly property var choices: [{ id: "", name: "The theme in use" }].concat(page.themes.filter(t => !t.missing).map(t => ({ id: String(t.id), name: String(t.name) })))
    spacing: 0

    Repeater {
        model: [
            { key: "day_theme", setting: "day-theme", label: "Day theme", icon: "weather-clear", help: "The theme to use when uQ is light: picking Light, the quick settings switch or the schedule's morning change to it." },
            { key: "night_theme", setting: "night-theme", label: "Night theme", icon: "weather-clear-night", help: "The theme to use when uQ is dark: picking Dark, the quick settings switch or the schedule's evening change to it." }
        ]
        SettingRow {
            id: row
            required property var modelData
            settingId: modelData.setting
            iconName: modelData.icon
            label: modelData.label
            help: modelData.help
            highlight: App.highlight
            enabled: page.ready
            Layout.fillWidth: true
            UqComboBox {
                id: box
                objectName: row.modelData.setting + "-combo"
                readonly property string value: String(page.appearance[row.modelData.key] || "")
                model: rows.choices.map(c => c.name)
                currentIndex: Math.max(0, rows.choices.findIndex(c => c.id === box.value))
                Accessible.name: row.modelData.label
                Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                onActivated: index => {
                    const id = rows.choices[index].id;
                    page.field(row.modelData.key, id === "" ? null : id);
                    box.currentIndex = Qt.binding(() => Math.max(0, rows.choices.findIndex(c => c.id === box.value)));
                }
            }
        }
    }
}
