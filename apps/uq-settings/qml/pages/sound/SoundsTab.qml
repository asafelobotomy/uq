// Sound › Sounds: the sounds uQ and apps play for events (a message, a screenshot, a plugged-in
// device, low battery). One switch for all of them, their loudness, the pack they come from, and
// which groups and events play, each event with its own choice: the pack's sound, none, another
// pack's or a file of the person's own. Talks to SoundsModel, never to uqd. Pack, group and event
// names are uQ's own; a chosen file's name is shown through UqLabel (plain text) only.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    id: st

    readonly property var snap: {
        try {
            return JSON.parse(sounds.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool loaded: st.snap.pack !== undefined
    readonly property bool idle: st.loaded && !sounds.busy
    readonly property var packs: st.snap.packs || []
    readonly property var groups: st.snap.groups || []
    readonly property var events: st.snap.events || []
    readonly property bool on: st.snap.enabled === true
    /// The packs that can be played: installed, not Silent.
    readonly property var playable: st.packs.filter(p => p.installed && p.id !== "silent")
    /// Events chosen by hand or groups turned away from their default.
    readonly property bool changed: st.events.some(e => e.choice !== e.default) || st.groups.some(g => g.on !== g.default_on)
    /// The event the file dialog is choosing for.
    property string fileFor: ""

    title: "Sounds"
    iconName: "preferences-desktop-notification-bell"

    function pickFile(name) {
        st.fileFor = name;
        fileDialog.open();
    }

    SoundsModel {
        id: sounds
    }

    FileDialog {
        id: fileDialog
        title: "Choose a sound"
        fileMode: FileDialog.OpenFile
        nameFilters: ["Sound files (*.oga *.ogg *.wav *.flac *.opus)"] // jargon-ok: the file filter shows the files' extensions
        onAccepted: sounds.chooseFile(st.fileFor, String(selectedFile))
    }

    SettingsCard {
        title: "Event sounds"
        iconName: "preferences-desktop-notification-bell"
        help: "Short sounds for things that happen: a message, a screenshot, a device plugged in, low battery. Apps that play sounds for their own events follow these choices too."

        SwitchRow {
            settingId: "sound-events"
            highlight: App.highlight
            iconName: st.on ? "audio-volume-high" : "audio-volume-muted"
            label: "Play sounds for events"
            value: st.on
            enabled: st.idle
            Layout.fillWidth: true
            onChosen: v => sounds.setSetting("sounds.enabled", JSON.stringify(v))
        }
        ValueSlider {
            id: loud
            settingId: "sound-loudness"
            highlight: App.highlight
            iconName: "audio-volume-medium"
            label: "How loud"
            help: "Compared with everything else you hear. The volume of your speakers or headphones still applies."
            from: 0
            to: 100
            stepSize: 1
            value: st.snap.volume || 0
            busy: sounds.busy
            enabled: st.idle && st.on
            highLabel: Math.round(loud.slider.value) + "%"
            Layout.fillWidth: true
            onChosen: v => sounds.setSetting("sounds.volume", JSON.stringify(Math.round(v)))
        }
        RuleMessage {
            negative: true
            closable: false
            lines: sounds.error !== "" ? ["That wasn't done: " + sounds.error] : []
            Layout.fillWidth: true
        }
    }

    PackCard {
        tab: st
        store: sounds
    }

    SettingsCard {
        title: "What plays"
        iconName: "view-list-details"
        help: "Turn a whole group on or off, or choose an event's sound: the pack's, none, another pack's, or a sound file of your own."
        wide: true

        SettingRow {
            settingId: "sound-what-plays"
            highlight: App.highlight
            iconName: "edit-undo"
            label: st.changed ? "Some sounds are chosen by hand" : "Every event plays the pack's sound"
            Layout.fillWidth: true

            QQC2.Button {
                text: "Back to the pack's choices"
                icon.name: "edit-undo"
                visible: st.changed
                enabled: st.idle
                onClicked: sounds.resetChoices()
            }
        }
        Repeater {
            model: st.groups
            delegate: SoundGroup {
                tab: st
                store: sounds
            }
        }
    }
}
