// Shell › Corners and lock screen: what pushing the pointer into a corner does, and what the lock
// screen shows besides the time. Plain settings, read and written through PrefsModel.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    id: tab

    readonly property var snap: {
        try {
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool ready: App.uqdUp
    readonly property var corners: snap.corners || ({})
    readonly property var lock: snap.lockscreen || ({})
    readonly property var actions: [
        { id: "none", text: "Nothing" },
        { id: "overview", text: "Every workspace and its windows" },
        { id: "desktop", text: "Show the desktop, and back" },
        { id: "appmenu", text: "App menu" },
        { id: "lookseedo", text: "look=see>do_" },
        { id: "notifications", text: "Notifications" },
        { id: "quicksettings", text: "Quick settings" },
        { id: "lock", text: "Lock the screen" },
        { id: "screenoff", text: "Turn the screen off" }
    ]

    function set(key, value) {
        pm.setSetting(key, JSON.stringify(value));
    }

    title: "Corners and lock screen"
    iconName: "system-lock-screen"
    Component.onCompleted: pm.refresh()

    PrefsModel {
        id: pm
    }
    Connections {
        target: App
        function onUqdUpChanged() {
            if (App.uqdUp)
                pm.refresh();
        }
    }

    ErrorCard {
        visible: pm.error !== ""
        title: "That change wasn't applied"
        detail: pm.error
        Layout.fillWidth: true
    }

    component CornerRow: SettingRow {
        id: row
        property string corner: ""
        highlight: App.highlight
        enabled: tab.ready
        Layout.fillWidth: true

        UqComboBox {
            objectName: "corner-" + row.corner
            textRole: "text"
            valueRole: "id"
            model: tab.actions
            enabled: tab.ready && !pm.busy
            Accessible.name: row.label
            currentIndex: Math.max(0, tab.actions.findIndex(a => a.id === tab.corners[row.corner]))
            onActivated: index => tab.set("corners." + row.corner, tab.actions[index].id)
        }
    }

    SettingsCard {
        title: "Screen corners"
        iconName: "transform-crop"
        help: "Push the pointer into a corner and hold it there for a moment. Nothing happens while an app fills the screen or you are dragging."

        CornerRow {
            corner: "top_left"
            settingId: "screen-corners"
            iconName: "go-up"
            label: "Top left"
        }
        CornerRow {
            corner: "top_right"
            settingId: "corner-top-right"
            iconName: "go-up"
            label: "Top right"
        }
        CornerRow {
            corner: "bottom_left"
            settingId: "corner-bottom-left"
            iconName: "go-down"
            label: "Bottom left"
        }
        CornerRow {
            corner: "bottom_right"
            settingId: "corner-bottom-right"
            iconName: "go-down"
            label: "Bottom right"
        }
    }

    SettingsCard {
        title: "Lock screen"
        iconName: "system-lock-screen"
        help: "Anyone who walks past the locked computer sees what you turn on here."

        SwitchRow {
            settingId: "lock-media"
            iconName: "media-playback-start"
            label: "What is playing, with its controls"
            highlight: App.highlight
            enabled: tab.ready
            value: tab.lock.media === true
            onChosen: v => tab.set("lockscreen.media", v)
            Layout.fillWidth: true
        }
        SwitchRow {
            settingId: "lock-battery"
            iconName: "battery-good"
            label: "Battery"
            highlight: App.highlight
            enabled: tab.ready
            value: tab.lock.battery === true
            onChosen: v => tab.set("lockscreen.battery", v)
            Layout.fillWidth: true
        }
        SwitchRow {
            settingId: "lock-notifications"
            iconName: "notifications"
            label: "How many notifications each app sent"
            help: "Only the app's name and a number, never what a notification says."
            highlight: App.highlight
            enabled: tab.ready
            value: tab.lock.notifications === true
            onChosen: v => tab.set("lockscreen.notifications", v)
            Layout.fillWidth: true
        }
    }
}
