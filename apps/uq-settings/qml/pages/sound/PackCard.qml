// Sound › Sounds › Sound pack: every pack as a row to pick, with a play button that plays a few
// of its sounds one after another. A pack that isn't installed is shown greyed out.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    required property var tab
    required property var store

    /// What the play button plays: a message, then a finished task, then a warning.
    readonly property var sample: ["message-new-instant", "complete", "dialog-warning"]
    property string playing: ""
    property int step: 0

    title: "Sound pack"
    iconName: "folder-sound"
    help: "Every pack has a sound for every event. uQ's packs are free for anyone to use (CC0)."

    function play(id) {
        card.playing = id;
        card.step = 0;
        card.store.preview(id, card.sample[0]);
        demo.restart();
    }

    Timer {
        id: demo
        interval: 700
        onTriggered: {
            card.step += 1;
            if (card.step < card.sample.length) {
                card.store.preview(card.playing, card.sample[card.step]);
                demo.restart();
            } else {
                card.playing = "";
            }
        }
    }

    SettingRow {
        settingId: "sound-pack"
        highlight: App.highlight
        iconName: "folder-sound"
        label: "Sounds come from"
        Layout.fillWidth: true

        UqLabel {
            text: {
                const p = card.tab.packs.find(p => p.id === card.tab.snap.pack);
                return p ? String(p.label) : String(card.tab.snap.pack || "");
            }
            font.bold: true
        }
    }
    Repeater {
        model: card.tab.packs
        delegate: QQC2.ItemDelegate {
            id: row
            required property var modelData
            readonly property bool current: card.tab.snap.pack === row.modelData.id
            enabled: card.tab.idle && row.modelData.installed
            highlighted: row.current
            Accessible.name: "Use the " + String(row.modelData.label) + " sounds"
            Layout.fillWidth: true
            background: UqPick {
                selected: row.current
                hovered: row.hovered
                focused: row.visualFocus
            }
            onClicked: card.store.setSetting("sounds.pack", JSON.stringify(row.modelData.id))
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Kirigami.Icon {
                    source: row.modelData.id === "silent" ? "audio-volume-muted" : "folder-sound"
                    implicitWidth: Kirigami.Units.iconSizes.smallMedium
                    implicitHeight: implicitWidth
                    opacity: row.modelData.installed ? 1 : 0.4
                }
                ColumnLayout {
                    spacing: 0
                    Layout.fillWidth: true
                    UqLabel {
                        text: String(row.modelData.label)
                        highlighted: row.current
                        font.bold: row.current
                        Layout.fillWidth: true
                    }
                    UqLabel {
                        text: row.modelData.installed ? String(row.modelData.blurb) : String(row.modelData.blurb) + " (not installed)"
                        highlighted: row.current
                        opacity: 0.7
                        font.pointSize: Kirigami.Theme.smallFont.pointSize
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
                QQC2.ToolButton {
                    visible: row.modelData.id !== "silent"
                    icon.name: card.playing === row.modelData.id ? "media-playback-playing" : "media-playback-start"
                    enabled: row.modelData.installed
                    display: QQC2.AbstractButton.IconOnly
                    Accessible.name: "Listen to the " + String(row.modelData.label) + " sounds"
                    QQC2.ToolTip.text: "Listen"
                    QQC2.ToolTip.visible: hovered
                    onClicked: card.play(row.modelData.id)
                }
            }
        }
    }
}
