// Displays › Brightness: which desktop monitors uQ may change the brightness of. Monitors take
// that over their video cable, and a few handle it badly, so each is turned on by hand. The
// sliders themselves are in quick settings, and the brightness keys work too.
import QtQuick
import QtQuick.Controls as QQC2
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
    readonly property var chosen: snap.brightness && snap.brightness.screens || []
    /// What the last look found, null before the first: `{tool, screens: [{id, label, output}]}`.
    readonly property var found: snap.screens || null
    readonly property bool noTool: tab.found !== null && tab.found.tool === false
    readonly property var rows: {
        const seen = tab.found ? tab.found.screens || [] : [];
        // One that is turned on but away now can still be turned off.
        const away = tab.chosen.filter(id => !seen.some(s => s.id === id)).map(id => ({ id: id, label: id.split(":")[1] || id, away: true }));
        return seen.concat(away);
    }

    function setOn(id, on) {
        const others = tab.chosen.filter(c => c !== id);
        pm.setSetting("brightness.screens", JSON.stringify(on ? others.concat([id]) : others));
    }

    title: "Brightness"
    iconName: "brightness-high"
    // Looking asks every monitor, so it waits until the tab is opened.
    onVisibleChanged: if (visible && tab.found === null && tab.ready) pm.findScreens()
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

    SettingsCard {
        title: "Desktop monitors"
        iconName: "video-display"
        help: "Turn a monitor on here to set its brightness in quick settings and with the brightness keys. If a monitor flickers or gets stuck, turn it off here and use its own buttons."

        SettingRow {
            settingId: "monitor-brightness"
            iconName: "view-refresh"
            label: "Find monitors"
            highlight: App.highlight
            enabled: tab.ready
            Layout.fillWidth: true

            QQC2.BusyIndicator {
                running: pm.busy
                visible: running
                implicitWidth: Kirigami.Units.iconSizes.smallMedium
                implicitHeight: implicitWidth
            }
            QQC2.Button {
                objectName: "findScreens"
                text: "Look again"
                enabled: tab.ready && !pm.busy
                onClicked: pm.findScreens()
            }
        }
        UqLabel {
            objectName: "noDdcutil"
            visible: tab.noTool
            text: "This needs the ddcutil package. Install it, then log out and in once."
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
        UqLabel {
            objectName: "noMonitors"
            visible: tab.found !== null && !tab.noTool && tab.rows.length === 0
            text: "No connected monitor takes brightness commands. Some have a DDC/CI switch in their own menu that must be on."
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
        Repeater {
            model: tab.rows
            delegate: SwitchRow {
                required property var modelData
                objectName: "monitorBrightness"
                iconName: "video-display"
                label: String(modelData.label) + (modelData.away ? " (not connected)" : modelData.output ? " (" + modelData.output + ")" : "")
                enabled: tab.ready && !pm.busy
                value: tab.chosen.indexOf(modelData.id) >= 0
                onChosen: v => tab.setOn(modelData.id, v)
                Layout.fillWidth: true
            }
        }
        SwitchRow {
            objectName: "brightnessLinked"
            settingId: "brightness-linked"
            iconName: "link"
            label: "Same brightness on every screen"
            highlight: App.highlight
            visible: tab.chosen.length > 0
            enabled: tab.ready
            value: !tab.snap.brightness || tab.snap.brightness.linked !== false
            onChosen: v => pm.setSetting("brightness.linked", JSON.stringify(v))
            Layout.fillWidth: true
        }
    }
}
