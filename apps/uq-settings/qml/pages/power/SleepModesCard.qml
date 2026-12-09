// Power's Sleep modes card: whether hibernation works here, and a button that turns it on
// through Bindle (a swap file as big as memory; Bindle asks for the password). Once it works,
// "When you…" also offers Hibernate, Sleep then hibernate, and Sleep and save to disk.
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
    property bool idle: false
    property var sleep: ({})
    signal turnOn

    readonly property var can: sleep.can || ({})
    readonly property string state: String(can.hibernate || "unknown")
    readonly property bool works: state === "yes" || state === "challenge"
    // The swap file Bindle makes: memory rounded up to whole GiB.
    readonly property int needGb: Math.floor(Number(sleep.memory_mib || 0) / 1024) + 1

    objectName: "sleepModes"
    title: "Sleep modes"
    iconName: "system-suspend-hibernate"
    help: "Hibernate saves everything you have open to the disk and turns the computer off; it starts again where you left off, using no battery meanwhile. Sleep, then hibernate sleeps first and hibernates before the battery runs out. Sleep and save to disk sleeps, but also saves, so a power cut loses nothing."
    visible: card.loaded

    SettingRow {
        settingId: "sleep-modes"
        iconName: "system-hibernate"
        label: "Hibernation"
        highlight: App.highlight
        Layout.fillWidth: true

        UqLabel {
            objectName: "hibernateState"
            text: card.works ? (card.state === "challenge" ? "On, asks for a password" : "On") : card.state === "unknown" ? "Can't tell" : "Off"
            opacity: 0.8
        }
    }
    UqLabel {
        objectName: "hibernateOnNote"
        visible: card.works
        text: "Choose Hibernate, Sleep then hibernate, or Sleep and save to disk under “When you…” above."
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
    }
    RowLayout {
        visible: !card.works && card.sleep.bindle === true
        spacing: Kirigami.Units.largeSpacing
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing

        UqLabel {
            text: "Turning it on makes a swap file of about " + card.needGb + " GB, the size of your memory."
            wrapMode: Text.Wrap
            opacity: 0.8
            Layout.fillWidth: true
        }
        QQC2.Button {
            objectName: "hibernateOn"
            text: "Turn on…"
            icon.name: "system-hibernate"
            enabled: card.idle
            onClicked: card.turnOn()
        }
    }
    UqLabel {
        objectName: "hibernateNoBindle"
        visible: !card.works && card.sleep.bindle === false
        text: "Bindle turns hibernation on, and it isn't installed. Install it to turn hibernation on here."
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
    }
}
