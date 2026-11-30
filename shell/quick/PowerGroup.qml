pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Widgets
import Quickshell.Services.UPower
import "../core"
import "../notif"
import "../logic/quick.js" as Q
import "../logic/quickui.js" as U
import "../osk"

// Quick settings and the battery dropdown: power profile, battery, Do Not Disturb and Stay awake. Each row shows only
// when its backend is there: power-profiles-daemon, a present laptop battery, noti-fi.
ColumnLayout {
    id: root

    // PowerProfiles exposes no "daemon present" property in 0.3.1, and its profile is an enum
    // that reads PowerSaver (0) when the daemon is absent. So the selector shows only when the
    // profile is defined and the daemon's D-Bus service file is installed (either bus name).
    property bool ppdInstalled: ppdNew.loaded || ppdOld.loaded
    readonly property bool hasProfiles: ppdInstalled && PowerProfiles.profile !== undefined
    readonly property var battery: U.laptopBattery(UPower.displayDevice, UPower.devices.values)
    readonly property string batteryText: {
        var b = battery;
        if (!b)
            return "";
        var charging = b.state === UPowerDeviceState.Charging;
        return Q.batteryLabel(b.percentage * 100, charging,
            b.state === UPowerDeviceState.Discharging ? b.timeToEmpty : 0,
            charging ? b.timeToFull : 0, b.state === UPowerDeviceState.FullyCharged);
    }

    spacing: Theme.gapIn * 2

    FileView {
        id: ppdNew
        path: "/usr/share/dbus-1/system-services/org.freedesktop.UPower.PowerProfiles.service"
        printErrors: false
    }
    FileView {
        id: ppdOld
        path: "/usr/share/dbus-1/system-services/net.hadess.PowerProfiles.service"
        printErrors: false
    }

    UqText {
        text: "Power"
        color: Theme.textMuted
        font.bold: true
    }

    // --- battery ---
    RowLayout {
        visible: root.battery !== null
        Layout.fillWidth: true
        spacing: Theme.gapIn * 2
        Accessible.role: Accessible.StaticText
        Accessible.name: "Battery " + root.batteryText

        IconImage {
            implicitSize: 18
            Layout.preferredWidth: 18
            Layout.preferredHeight: 18
            source: root.battery ? Quickshell.iconPath(root.battery.iconName, true) : ""
        }
        UqText {
            Layout.fillWidth: true
            text: root.batteryText
        }
    }

    // --- power profile ---
    RowLayout {
        visible: root.hasProfiles
        Layout.fillWidth: true
        spacing: Theme.gapIn

        Repeater {
            model: U.profileOptions(PowerProfiles.hasPerformanceProfile)
            delegate: Rectangle {
                id: seg
                required property int modelData
                readonly property bool current: PowerProfiles.profile === modelData
                readonly property string label: Q.profileLabel(modelData)
                Layout.fillWidth: true
                implicitHeight: 28
                radius: Theme.radiusControl
                color: current ? Theme.accent : (segMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt)
                Behavior on color { ColorAnimation { duration: Motion.fast } }
                activeFocusOnTab: true
                border.color: Theme.accent
                border.width: activeFocus && !current ? 1 : 0
                Accessible.role: Accessible.RadioButton
                Accessible.checkable: true
                Accessible.checked: current
                Accessible.name: "Power profile " + label
                Accessible.onPressAction: seg.choose()
                Keys.onSpacePressed: seg.choose()
                Keys.onReturnPressed: seg.choose()

                function choose() {
                    if (!seg.current)
                        PowerProfiles.profile = seg.modelData;
                }

                UqText {
                    anchors.fill: parent
                    anchors.leftMargin: Theme.gapIn
                    anchors.rightMargin: Theme.gapIn
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    text: seg.label
                    color: seg.current ? Theme.accentText : Theme.text
                }
                MouseArea {
                    id: segMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: seg.choose()
                }
            }
        }
    }

    // --- Do Not Disturb (whichever notification backend is in use) ---
    ToggleRow {
        visible: NotifBackend.available
        glyph: "🔕"
        label: "Do Not Disturb"
        on: NotifBackend.dnd
        onToggled: NotifBackend.setDnd(!NotifBackend.dnd)
    }

    // --- Stay awake ---
    ToggleRow {
        glyph: "☕"
        label: "Stay awake"
        on: StayAwake.enabled
        onToggled: StayAwake.enabled = !StayAwake.enabled
    }

    // --- On-screen keyboard ---
    ToggleRow {
        objectName: "oskToggle"
        glyph: "⌨"
        label: "On-screen keyboard"
        on: OskState.open
        onToggled: {
            OskState.toggle();
            // Out of the way, so what the keyboard types has somewhere to go.
            if (OskState.open)
                Surfaces.close();
        }
    }
}
