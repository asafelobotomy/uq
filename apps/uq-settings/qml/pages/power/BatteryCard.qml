// Power's Battery card: the charge as a gauge, time left, and health (UPower).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    // Passed in from PowerPage.qml.
    property bool loaded: false
    property var power: ({})
    readonly property var battery: power.battery || null

    /// The battery icon for a charge level, charging or not.
    function batteryIcon(pct, charging) {
        const step = Math.max(0, Math.min(100, Math.round(pct / 10) * 10));
        const name = "battery-" + (step < 100 ? (step < 10 ? "00" : "0") : "") + step;
        return charging ? name + "-charging" : name;
    }

    title: "Battery"
    iconName: card.battery ? card.batteryIcon(card.battery.percentage, card.battery.state === "Charging") : "battery-missing"

    // The charge, as a gauge with the number in it.
    RowLayout {
        objectName: "batteryGauge"
        visible: card.battery !== null
        spacing: Kirigami.Units.largeSpacing
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
        Layout.rightMargin: Kirigami.Units.largeSpacing
        Accessible.role: Accessible.ProgressBar
        Accessible.name: card.battery ? "Battery " + card.battery.percentage + "%, " + String(card.battery.state).toLowerCase() : ""

        RowLayout {
            spacing: 0
            Layout.fillWidth: true
            Rectangle {
                id: shell
                readonly property real pct: card.battery ? Math.max(0, Math.min(100, Number(card.battery.percentage))) : 0
                Layout.fillWidth: true
                implicitHeight: Kirigami.Units.gridUnit * 2.5
                radius: Kirigami.Units.cornerRadius * 2
                color: "transparent"
                border.width: Math.max(1, Kirigami.Units.smallSpacing / 2)
                border.color: Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, 0.5)

                Rectangle {
                    anchors.left: parent.left
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    anchors.margins: Kirigami.Units.smallSpacing
                    width: Math.max(0, (parent.width - Kirigami.Units.smallSpacing * 2) * shell.pct / 100)
                    radius: Kirigami.Units.cornerRadius
                    color: shell.pct <= 10 ? Kirigami.Theme.negativeTextColor : shell.pct <= 25 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.positiveTextColor
                    Behavior on width {
                        NumberAnimation { duration: Kirigami.Units.longDuration }
                    }
                }
                RowLayout {
                    anchors.centerIn: parent
                    spacing: Kirigami.Units.smallSpacing
                    Kirigami.Icon {
                        visible: card.battery !== null && card.battery.state === "Charging"
                        source: "battery-full-charging"
                        implicitWidth: Kirigami.Units.iconSizes.small
                        implicitHeight: Kirigami.Units.iconSizes.small
                        Accessible.ignored: true
                    }
                    UqLabel {
                        objectName: "batteryPercent"
                        text: card.battery ? card.battery.percentage + "%" : ""
                        font.bold: true
                        font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.3
                    }
                }
            }
            // The battery's tip.
            Rectangle {
                implicitWidth: Kirigami.Units.smallSpacing
                implicitHeight: shell.implicitHeight / 2.5
                radius: Kirigami.Units.cornerRadius / 2
                color: Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, 0.5)
            }
        }
    }
    SettingRow {
        settingId: "battery"
        iconName: card.battery ? "chronometer" : "battery-missing"
        label: card.battery ? String(card.battery.state) : "No battery found"
        highlight: App.highlight
        visible: card.power.available === true
        Layout.fillWidth: true

        UqLabel {
            objectName: "batteryTime"
            visible: card.battery !== null && card.battery.time !== ""
            text: card.battery ? String(card.battery.time) : ""
            opacity: 0.8
        }
    }
    SettingRow {
        objectName: "batteryHealth"
        visible: card.battery !== null && card.battery.health !== null
        iconName: "security-high"
        label: "Health"
        help: "How much charge the battery holds now, compared with when it was new."
        Layout.fillWidth: true

        UqLabel {
            text: card.battery && card.battery.health !== null ? card.battery.health + "%" : ""
            opacity: 0.8
        }
    }
    ErrorCard {
        objectName: "upowerMissing"
        visible: card.loaded && card.power.available === false
        title: "Not available"
        detail: String(card.power.text || "")
        Layout.fillWidth: true
    }
}
