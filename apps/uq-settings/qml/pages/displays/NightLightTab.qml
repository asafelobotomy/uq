// Displays › Night light: warmer colours in the evening. The switch, the warmth and the hours are
// plain settings of the settings service, so the tab has its own PrefsModel; the same switch is
// in quick settings.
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
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var night: snap.night || ({})
    readonly property bool ready: App.uqdUp
    readonly property string schedule: night.schedule || "sun"
    readonly property bool noPlace: schedule === "sun" && snap.has_location === false
    readonly property var scheduleNames: ({ always: "All day", sun: "Sunset to sunrise", custom: "Set hours" })

    function set(key, value) {
        pm.setSetting(key, JSON.stringify(value));
    }

    title: "Night light"
    iconName: "redshift-status-on"

    Component.onCompleted: pm.refresh()

    PrefsModel {
        id: pm
    }
    Connections {
        target: App
        function onUqdUpChanged() {
            if (App.uqdUp)
                pm.refresh();
        }
    }

    SettingsCard {
        title: "Night light"
        iconName: "redshift-status-on"
        help: "Makes the screen's colours warmer, which is easier on the eyes at night."

        SwitchRow {
            objectName: "nightEnabled"
            settingId: "night-light"
            iconName: "redshift-status-on"
            label: "Night light"
            highlight: App.highlight
            enabled: tab.ready && !pm.busy
            value: tab.night.enabled === true
            onChosen: v => tab.set("night.enabled", v)
            Layout.fillWidth: true
        }
        ValueSlider {
            id: warmth
            objectName: "nightWarmth"
            busy: pm.busy
            settingId: "night-warmth"
            iconName: "color-management"
            label: "Warmth"
            highlight: App.highlight
            enabled: tab.ready
            // The slider runs the way people read it: further right is warmer (fewer kelvin).
            from: 0
            to: 5000
            stepSize: 100
            lowLabel: "Cooler"
            highLabel: "Warmer"
            value: 6000 - (tab.night.temperature || 4000)
            onChosen: v => tab.set("night.temperature", 6000 - Math.round(v / 100) * 100)
            Layout.fillWidth: true

            UqLabel {
                objectName: "nightKelvin"
                text: (6000 - Math.round(warmth.slider.value / 100) * 100) + " K"
                horizontalAlignment: Text.AlignRight
                Layout.minimumWidth: Kirigami.Units.gridUnit * 3
            }
        }
        UqLabel {
            objectName: "nightError"
            visible: pm.error !== ""
            text: pm.error
            wrapMode: Text.Wrap
            color: Kirigami.Theme.negativeTextColor
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
        }
    }

    SettingsCard {
        title: "When it is on"
        iconName: "chronometer"

        SettingRow {
            settingId: "night-schedule"
            iconName: "view-calendar-day"
            label: "On"
            highlight: App.highlight
            enabled: tab.ready
            Layout.fillWidth: true

            QQC2.ButtonGroup {
                id: scheduleGroup
            }
            Repeater {
                model: ["always", "sun", "custom"]
                ChoiceButton {
                    id: choice
                    required property string modelData
                    objectName: "night-" + modelData
                    checkable: true
                    checked: tab.schedule === modelData
                    QQC2.ButtonGroup.group: scheduleGroup
                    Accessible.name: tab.scheduleNames[modelData]
                    label: tab.scheduleNames[choice.modelData]
                    onClicked: {
                        tab.set("night.schedule", modelData);
                        checked = Qt.binding(() => tab.schedule === modelData);
                    }
                }
            }
        }
        UqLabel {
            objectName: "nightNoPlace"
            visible: tab.noPlace
            text: "Sunset and sunrise need your place, which is set with the weather in Date and time. Until then the hours below are used."
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
        }
        Repeater {
            model: [{ key: "from", label: "Turns on at", id: "night-from" }, { key: "to", label: "Turns off at", id: "night-to" }]
            SettingRow {
                id: hourRow
                required property var modelData
                settingId: modelData.id
                iconName: "clock"
                label: modelData.label
                highlight: App.highlight
                visible: tab.schedule === "custom" || tab.noPlace
                enabled: tab.ready && !pm.busy
                Layout.fillWidth: true

                QQC2.TextField {
                    id: field
                    objectName: hourRow.modelData.id
                    text: tab.night[hourRow.modelData.key] || ""
                    inputMask: "99:99"
                    validator: RegularExpressionValidator {
                        regularExpression: /^([01][0-9]|2[0-3]):[0-5][0-9]$/
                    }
                    Accessible.name: hourRow.modelData.label
                    implicitWidth: Kirigami.Units.gridUnit * 5
                    onEditingFinished: {
                        if (acceptableInput && text !== tab.night[hourRow.modelData.key])
                            tab.set("night." + hourRow.modelData.key, text);
                        text = Qt.binding(() => tab.night[hourRow.modelData.key] || "");
                    }
                }
            }
        }
    }
}
