// Input › Mouse: what the pointer does to windows, and when it hides. These are plain settings
// of the settings service, so the card has its own PrefsModel.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    // The Input page, passed in from MouseTab.qml.
    property var host

    readonly property var snap: {
        try {
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var pointer: snap.pointer || ({})
    readonly property alias error: pm.error

    function set(key, value) {
        pm.setSetting(key, JSON.stringify(value));
    }

    title: "Pointer and windows"
    iconName: "tool-pointer"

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

    SwitchRow {
        objectName: "focusFollows"
        settingId: "focus-follows-pointer"
        iconName: "window"
        label: "A window takes the keyboard when the pointer moves onto it"
        help: "Off means you click a window to type in it."
        highlight: App.highlight
        enabled: card.host.ready && !pm.busy
        value: card.pointer.focus_follows === true
        onChosen: v => card.set("pointer.focus_follows", v)
        Layout.fillWidth: true
    }
    SwitchRow {
        objectName: "hideWhileTyping"
        settingId: "hide-pointer-typing"
        iconName: "input-keyboard"
        label: "Hide the pointer while typing"
        highlight: App.highlight
        enabled: card.host.ready && !pm.busy
        value: card.pointer.hide_while_typing === true
        onChosen: v => card.set("pointer.hide_while_typing", v)
        Layout.fillWidth: true
    }
    OverrideSpin {
        objectName: "hideAfter"
        busy: pm.busy
        settingId: "hide-pointer-idle"
        iconName: "chronometer"
        label: "Hide the pointer when it stays still for"
        highlight: App.highlight
        enabled: card.host.ready
        from: 1
        to: 600
        fallback: 5
        unit: "s"
        useLabel: "Never"
        value: card.pointer.hide_after === undefined ? null : card.pointer.hide_after
        onChosen: v => card.set("pointer.hide_after", v)
        Layout.fillWidth: true
    }
    UqLabel {
        objectName: "pointerError"
        visible: pm.error !== ""
        text: pm.error
        wrapMode: Text.Wrap
        color: Kirigami.Theme.negativeTextColor
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
        Layout.rightMargin: Kirigami.Units.largeSpacing
    }
}
