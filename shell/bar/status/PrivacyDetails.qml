import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../services"

// The privacy indicator's dropdown: what is in use and by which apps. App names come from
// PipeWire and /proc, so they only reach UqText.
ColumnLayout {
    id: details

    spacing: Theme.gapIn
    width: Theme.fontSize * 22

    UqText {
        text: PrivacyUse.active ? "In use now" : "Nothing is using the microphone, camera or screen"
        baseBold: true
        Layout.fillWidth: true
    }
    Repeater {
        model: PrivacyUse.rows
        delegate: ColumnLayout {
            required property var modelData
            spacing: 0
            Layout.fillWidth: true
            UqText {
                text: modelData.label
                Layout.fillWidth: true
            }
            UqText {
                visible: modelData.apps.length > 0
                text: modelData.apps.join(", ")
                color: Theme.textMuted
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
    }
    UqText {
        text: "Closing the app stops it."
        color: Theme.textMuted
        Layout.fillWidth: true
    }
}
