// Problems › Drive health: every drive, how it is doing by its own account (bad spots, wear, heat),
// what is wrong and what to do. uqd gives the warning when something new turns up; "Check now" has
// the drives look again. Names come from the drives, so every one is shown through UqLabel (plain
// text). uq_core::drive_health has the rules.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "drives.js" as DH

SettingsCard {
    id: card

    // Passed in from ProblemsPage.qml.
    property bool loaded: false
    property bool busy: false
    property var health: ({})
    signal check

    readonly property var drives: health.drives || []
    readonly property bool available: health.available === true

    function levelColor(l) {
        switch (l) {
        case "failing":
            return Kirigami.Theme.negativeTextColor;
        case "watch":
            return Kirigami.Theme.neutralTextColor;
        case "good":
            return Kirigami.Theme.positiveTextColor;
        }
        return Kirigami.Theme.disabledTextColor;
    }
    function levelIcon(l) {
        switch (l) {
        case "failing":
            return "dialog-error";
        case "watch":
            return "dialog-warning";
        case "good":
            return "emblem-ok-symbolic";
        }
        return "question";
    }
    objectName: "driveHealth"
    title: "Drive health"
    iconName: "drive-harddisk"
    help: "What each drive reports about its own condition. uQ looks every hour and tells you when a drive starts to fail or gets worse, so you can copy your files in time. A drive can also fail without a warning, so keep a backup."
    wide: true
    actions: [
        QQC2.Button {
            objectName: "checkDrives"
            text: "Check now"
            icon.name: "view-refresh"
            flat: true
            visible: card.available && card.drives.length > 0
            enabled: !card.busy
            Accessible.description: "Have every drive look at its condition again"
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            QQC2.ToolTip.text: "Have every drive look at its condition again. A sleeping disk wakes up for it."
            onClicked: card.check()
        }
    ]

    SettingRow {
        settingId: "drive-health"
        label: "Drives"
        highlight: App.highlight
        visible: card.drives.length === 0
        Layout.fillWidth: true

        UqLabel {
            objectName: "noDrives"
            text: !card.loaded ? "Looking…" : (card.available ? "No drives to show." : String(card.health.text || ""))
            opacity: 0.7
            wrapMode: Text.Wrap
        }
    }

    Repeater {
        model: card.drives
        delegate: RowLayout {
            id: drive

            required property var modelData
            readonly property string level: drive.modelData.level

            objectName: "drive"
            spacing: Kirigami.Units.largeSpacing
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                source: drive.modelData.kind === "ssd" ? "drive-harddisk-solidstate"
                      : (drive.modelData.kind === "hdd" ? "drive-harddisk" : "drive-removable-media")
                fallback: "drive-harddisk"
                implicitWidth: Kirigami.Units.iconSizes.medium
                implicitHeight: Kirigami.Units.iconSizes.medium
                Layout.alignment: Qt.AlignTop
                Accessible.ignored: true
            }
            ColumnLayout {
                spacing: 0
                Layout.fillWidth: true

                UqLabel {
                    text: drive.modelData.name
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    objectName: "drivePlace"
                    text: DH.placeText(drive.modelData)
                    opacity: 0.7
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    objectName: "driveFacts"
                    text: DH.factsText(drive.modelData)
                    visible: text !== ""
                    opacity: 0.7
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Repeater {
                    model: drive.modelData.findings
                    delegate: UqLabel {
                        required property var modelData
                        objectName: "driveFinding"
                        text: "• " + modelData.text
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
                UqLabel {
                    objectName: "driveAdvice"
                    text: drive.modelData.advice
                    visible: text !== ""
                    font.bold: drive.level === "failing"
                    opacity: drive.level === "unknown" ? 0.7 : 1
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
            }
            Kirigami.Icon {
                source: card.levelIcon(drive.level)
                color: card.levelColor(drive.level)
                isMask: true
                implicitWidth: Kirigami.Units.iconSizes.small
                implicitHeight: Kirigami.Units.iconSizes.small
                visible: drive.level !== "unknown"
                Layout.alignment: Qt.AlignTop
                Accessible.ignored: true
            }
            UqLabel {
                objectName: "driveLevel"
                text: DH.levelText(drive.level)
                color: card.levelColor(drive.level)
                font.bold: drive.level === "failing" || drive.level === "watch"
                Layout.alignment: Qt.AlignTop
            }
        }
    }
}
