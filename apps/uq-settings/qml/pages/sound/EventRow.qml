// One event under Sound › Sounds › What plays: its name, what it plays (the pack's sound, none,
// another pack's, or a file of the person's own) and a play button that plays it as chosen.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingRow {
    id: row

    required property var modelData
    required property var tab
    required property var store
    property bool groupOn: true
    readonly property var e: modelData
    readonly property string choice: String(row.e.choice)
    /// The other packs this event can take its sound from.
    readonly property var others: row.tab.playable.filter(p => p.id !== row.tab.snap.pack)
    /// [{label, choice}] in the order the box shows them; "file" opens the file dialog.
    readonly property var options: {
        const out = [{
                label: "The pack's sound",
                choice: "pack"
            }, {
                label: "No sound",
                choice: "none"
            }];
        for (const p of row.others)
            out.push({
                label: "From " + p.label,
                choice: "pack:" + p.id
            });
        if (row.choice.startsWith("file:"))
            out.push({
                label: "My file: " + row.choice.slice(5).split("/").pop(),
                choice: row.choice
            });
        else if (row.choice.startsWith("pack:") && !out.some(o => o.choice === row.choice))
            out.push({
                label: "From " + row.choice.slice(5),
                choice: row.choice
            });
        out.push({
            label: "A sound file of my own…",
            choice: "file"
        });
        return out;
    }
    readonly property int shown: Math.max(0, row.options.findIndex(o => o.choice === row.choice))

    label: String(row.e.label)
    opacity: row.groupOn && row.tab.on ? 1 : 0.55
    Layout.fillWidth: true
    Layout.leftMargin: Kirigami.Units.gridUnit

    UqComboBox {
        id: box
        model: row.options.map(o => o.label)
        currentIndex: row.shown
        enabled: row.tab.idle
        Accessible.name: "Sound for " + String(row.e.label)
        Layout.preferredWidth: Kirigami.Units.gridUnit * 12
        onActivated: index => {
            const c = row.options[index].choice;
            if (c === "file")
                row.tab.pickFile(row.e.name);
            else
                row.store.setEvent(row.e.name, c);
            box.currentIndex = Qt.binding(() => row.shown);
        }
    }
    QQC2.ToolButton {
        icon.name: "media-playback-start"
        enabled: row.tab.idle && row.e.heard === true
        display: QQC2.AbstractButton.IconOnly
        Accessible.name: "Play the sound for " + String(row.e.label)
        QQC2.ToolTip.text: row.e.heard === true ? "Play" : "No sound"
        QQC2.ToolTip.visible: hovered
        onClicked: row.store.playEvent(row.e.name)
    }
}
