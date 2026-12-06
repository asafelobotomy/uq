// Sound › Sounds › What plays: one group of events (Messages, Windows, Devices…) with its
// switch, then each event with its choice and a play button. The rows dim while the group is off.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

ColumnLayout {
    id: group

    required property var modelData
    required property int index
    required property var tab
    required property var store
    readonly property var g: modelData
    readonly property var rows: group.tab.events.filter(e => e.group === group.g.id)
    property bool open: false
    readonly property var icons: ({
            notifications: "notifications",
            alerts: "dialog-warning",
            session: "system-lock-screen",
            devices: "drive-removable-media",
            feedback: "audio-volume-medium",
            windows: "window",
            tasks: "download",
            terminal: "utilities-terminal",
            interface: "input-mouse"
        })

    spacing: 0
    Layout.fillWidth: true

    Kirigami.Separator {
        Layout.fillWidth: true
    }
    SettingRow {
        iconName: group.icons[group.g.id] || "folder-sound"
        label: String(group.g.label)
        Layout.fillWidth: true

        UqLabel {
            text: {
                if (!group.g.on)
                    return "Off";
                const n = group.rows.filter(e => e.choice !== "none").length;
                return n + " of " + group.rows.length + " play";
            }
            opacity: 0.7
        }
        QQC2.ToolButton {
            icon.name: group.open ? "collapse" : "expand"
            display: QQC2.AbstractButton.IconOnly
            Accessible.name: (group.open ? "Hide the " : "Show the ") + String(group.g.label) + " sounds"
            QQC2.ToolTip.text: group.open ? "Hide the events" : "Show the events"
            QQC2.ToolTip.visible: hovered
            onClicked: group.open = !group.open
        }
        QQC2.Switch {
            checked: !!group.g.on
            enabled: group.tab.idle && group.tab.on
            Accessible.name: String(group.g.label) + " sounds"
            onToggled: {
                group.store.setGroup(group.g.id, checked);
                checked = Qt.binding(() => !!group.g.on);
            }
        }
    }
    Repeater {
        model: group.open ? group.rows : []
        delegate: EventRow {
            tab: group.tab
            store: group.store
            groupOn: !!group.g.on
        }
    }
}
