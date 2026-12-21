// Problems › Stopped services: background programs that should be running and stopped, the
// person's own and the computer's, why and since when, each with Start again (the computer's ask
// for a password) and Hide. Names come from the services, so every one is shown through UqLabel
// (plain text). uq_core::diag::services has the rules.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "problems.js" as Words

SettingsCard {
    id: card

    // Passed in from ProblemsPage.qml.
    property bool loaded: false
    property bool busy: false
    property var services: []
    signal start(string unit, bool system)
    signal hide(string key)

    objectName: "stoppedServices"
    title: "Stopped services"
    iconName: "system-run"
    help: "Programs that work in the background, such as the one that shows notifications. One listed here stopped by itself and isn't running, so what it does isn't working."
    wide: true

    SettingRow {
        settingId: "stopped-services"
        label: "Background services"
        highlight: App.highlight
        visible: card.services.length === 0
        Layout.fillWidth: true

        UqLabel {
            objectName: "noStopped"
            text: card.loaded ? "All of them are fine." : "Looking…"
            opacity: 0.7
        }
    }

    Repeater {
        model: card.services
        delegate: RowLayout {
            id: service

            required property var modelData

            objectName: "stoppedService"
            spacing: Kirigami.Units.largeSpacing
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                source: "dialog-error"
                implicitWidth: Kirigami.Units.iconSizes.medium
                implicitHeight: Kirigami.Units.iconSizes.medium
                Layout.alignment: Qt.AlignTop
                Accessible.ignored: true
            }
            ColumnLayout {
                spacing: 0
                Layout.fillWidth: true

                UqLabel {
                    text: service.modelData.name
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    objectName: "serviceWhy"
                    text: service.modelData.why
                          + (service.modelData.since > 0 ? " · " + Words.when(service.modelData.since, new Date()) : "")
                    opacity: 0.7
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    UqLabel {
                        text: service.modelData.unit + (service.modelData.system ? " · for the whole computer" : "")
                        opacity: 0.5
                        font: Kirigami.Theme.smallFont
                    }
                    UqCopy {
                        objectName: "copyService"
                        copyText: [service.modelData.name, service.modelData.why, service.modelData.unit].join("\n")
                    }
                }
            }
            QQC2.Button {
                objectName: "startService"
                text: "Start again"
                icon.name: "media-playback-start"
                Accessible.name: "Start " + service.modelData.name + " again"
                enabled: !card.busy
                Layout.alignment: Qt.AlignTop
                onClicked: card.start(service.modelData.unit, service.modelData.system)
            }
            QQC2.ToolButton {
                objectName: "hideService"
                text: "Hide"
                icon.name: "view-hidden"
                display: QQC2.AbstractButton.IconOnly
                Accessible.name: "Hide " + service.modelData.name
                enabled: !card.busy
                Layout.alignment: Qt.AlignTop
                QQC2.ToolTip.text: "Hide until it stops again"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.hide(service.modelData.key)
            }
        }
    }
}
