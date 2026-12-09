import QtQuick
import QtQuick.Effects
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../../core"
import "../../services"

// The Status island's privacy indicator, there while an app uses the microphone, a camera or a
// shared screen (services/PrivacyUse.qml), on every bar at every size: an amber dot and one
// amber icon per kind (tinted, so it reads the same in every icon theme). A click lists which
// apps (PrivacyDetails.qml). Nothing animates.
StatusButton {
    id: btn
    objectName: "privacyButton"

    property int iconSize: 18
    // The dropdown's body, for the island's `toggleDrop`.
    readonly property Component details: Component { PrivacyDetails {} }
    readonly property bool on: Settings.values.privacy === undefined || Settings.values.privacy.indicator !== false

    visible: on && PrivacyUse.active
    name: PrivacyUse.spoken

    Rectangle {
        Layout.preferredWidth: 8
        Layout.preferredHeight: 8
        Layout.leftMargin: 2
        radius: 4
        color: Theme.warning
    }
    Repeater {
        model: PrivacyUse.rows
        delegate: Item {
            required property var modelData
            Layout.preferredWidth: btn.iconSize
            Layout.preferredHeight: btn.iconSize
            IconImage {
                id: glyph
                anchors.fill: parent
                visible: false
                source: Quickshell.iconPath(modelData.kind === "mic" ? "audio-input-microphone-symbolic"
                    : modelData.kind === "camera" ? "camera-web-symbolic" : "video-display-symbolic", true)
            }
            MultiEffect {
                anchors.fill: parent
                source: glyph
                // Lifted first: a dark symbolic icon would otherwise come out a dim brown.
                brightness: 0.7
                colorization: 1
                colorizationColor: Theme.warning
            }
        }
    }
}
