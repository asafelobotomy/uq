// Problems › Crashes: what crashed in uQ and in apps built on it, the same crash once with how
// often it happened, each with Copy report (the report, with window titles and names taken out,
// ready to paste into an issue), Open and Dismiss. Reasons and places come from crash reports, so
// every one is shown through UqLabel (plain text).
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
    property var crashes: []
    signal copyReport(string id)
    signal openReport(string id)
    signal dismiss(string id)

    objectName: "crashCard"
    title: "Crashes"
    iconName: "tools-report-bug"
    help: "When the shell, the lock screen, one of uQ's programs or an app built on uQ crashes, a report is saved here. It has the versions, the screens and the last things logged, with window titles and names taken out. Other apps' crashes are listed further down."
    wide: true
    actions: [
        QQC2.Button {
            objectName: "dismissAll"
            text: "Dismiss all"
            icon.name: "edit-clear-all"
            flat: true
            visible: card.crashes.length > 1
            enabled: !card.busy
            Accessible.description: "Take every crash off this page. The reports stay on disk"
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            QQC2.ToolTip.text: "Take every crash off this page (the reports stay on disk)"
            onClicked: card.dismiss("")
        },
        QQC2.Button {
            objectName: "copyNow"
            text: "Copy a report"
            icon.name: "edit-copy"
            flat: true
            enabled: !card.busy
            Accessible.description: "A report on how uQ is doing now, for a problem that isn't a crash"
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            QQC2.ToolTip.text: "A report on how uQ is doing now, for a problem that isn't a crash"
            onClicked: card.copyReport("")
        }
    ]

    SettingRow {
        settingId: "crashes"
        label: "Crash reports"
        highlight: App.highlight
        visible: card.crashes.length === 0
        Layout.fillWidth: true

        UqLabel {
            objectName: "noCrashes"
            text: card.loaded ? "No crashes. Nice." : "Looking…"
            opacity: 0.7
        }
    }

    Repeater {
        model: card.crashes
        delegate: RowLayout {
            id: crash

            required property var modelData

            objectName: "crash"
            spacing: Kirigami.Units.largeSpacing
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                source: "tools-report-bug"
                implicitWidth: Kirigami.Units.iconSizes.medium
                implicitHeight: Kirigami.Units.iconSizes.medium
                color: Kirigami.Theme.negativeTextColor
                Layout.alignment: Qt.AlignTop
                Accessible.ignored: true
            }
            ColumnLayout {
                spacing: 0
                Layout.fillWidth: true

                UqLabel {
                    text: crash.modelData.title
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    objectName: "crashWhen"
                    text: Words.timesText(crash.modelData, new Date()) + " · " + crash.modelData.reason
                          + ((crash.modelData.place || []).length > 0 ? " in " + crash.modelData.place[0] : "")
                    opacity: 0.7
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    UqLabel {
                        text: crash.modelData.code + " · " + crash.modelData.id
                        opacity: 0.5
                        font: Kirigami.Theme.smallFont
                    }
                    UqCopy {
                        objectName: "copyCrashCode"
                        copyText: [crash.modelData.title, crash.modelData.reason,
                            "Code: " + crash.modelData.code, "ID: " + crash.modelData.id].join("\n")
                    }
                }
            }
            QQC2.Button {
                objectName: "copyCrash"
                text: "Copy report"
                icon.name: "edit-copy"
                Accessible.name: "Copy the report on " + crash.modelData.title
                enabled: !card.busy
                Layout.alignment: Qt.AlignTop
                onClicked: card.copyReport(crash.modelData.id)
            }
            QQC2.ToolButton {
                objectName: "openCrash"
                text: "Open"
                icon.name: "document-open"
                display: QQC2.AbstractButton.IconOnly
                Accessible.name: "Open the report on " + crash.modelData.title
                enabled: !card.busy
                Layout.alignment: Qt.AlignTop
                QQC2.ToolTip.text: "Open the report"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.openReport(crash.modelData.id)
            }
            QQC2.ToolButton {
                objectName: "dismissCrash"
                text: "Dismiss"
                icon.name: "window-close"
                display: QQC2.AbstractButton.IconOnly
                Accessible.name: "Dismiss " + crash.modelData.title
                enabled: !card.busy
                Layout.alignment: Qt.AlignTop
                QQC2.ToolTip.text: crash.modelData.count > 1 ? "Dismiss all " + crash.modelData.count + " (the reports stay on disk)"
                                                             : "Dismiss (the report stays on disk)"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.dismiss(crash.modelData.id)
            }
        }
    }
}
