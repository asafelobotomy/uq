// Sound › Input › Clear voice: takes background noise out of the microphone while an app
// records. Talks to SoundsModel (the `sounds.clear_voice` setting), never to uqd.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    readonly property var snap: {
        try {
            return JSON.parse(sounds.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool installed: card.snap.clear_voice_ready === true

    title: "Clear voice"
    iconName: "audio-input-microphone"
    wide: true
    help: "Takes fans, typing and other background noise out of your microphone, in every app. It is done on this computer and only while an app is recording."

    SoundsModel {
        id: sounds
    }

    SwitchRow {
        settingId: "sound-clear-voice"
        highlight: App.highlight
        iconName: "audio-input-microphone"
        label: "Take background noise out of my voice"
        help: "Turn it off to record music or anything else that isn't speech."
        value: card.snap.clear_voice === true
        enabled: !sounds.busy && (card.installed || card.snap.clear_voice === true)
        Layout.fillWidth: true
        onChosen: v => sounds.setSetting("sounds.clear_voice", JSON.stringify(v))
    }
    RuleMessage {
        closable: false
        lines: card.snap.pack !== undefined && !card.installed ? ["The noise filter isn't installed. Install the package noise-suppression-for-voice to use this."] : []
        Layout.fillWidth: true
    }
    RuleMessage {
        negative: true
        closable: false
        lines: sounds.error !== "" ? ["That wasn't done: " + sounds.error] : []
        Layout.fillWidth: true
    }
}
