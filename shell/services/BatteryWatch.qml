import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import "../core"
import "../logic/quickui.js" as U
import "../logic/battery.js" as B

// The charger and battery sounds, and the low-battery warning: a notification (with its sound)
// at 10% and again at 5% while on battery, once each per discharge (logic/battery.js). The
// charger going in or out plays power-plug / power-unplug, and a full battery battery-full. No
// windows, so it loads headless. Nothing for the first few seconds: the readings at startup
// are not events.
Scope {
    id: root

    readonly property var battery: U.laptopBattery(UPower.displayDevice, UPower.devices.values)
    readonly property bool onBattery: UPower.onBattery
    readonly property real percent: root.battery ? root.battery.percentage * 100 : NaN
    readonly property bool discharging: root.battery !== null && root.battery.state === UPowerDeviceState.Discharging
    readonly property bool full: root.battery !== null && root.battery.state === UPowerDeviceState.FullyCharged
    property bool settled: false
    property int warned: 0

    Timer {
        interval: 4000
        running: true
        onTriggered: {
            root.settled = true;
            root.check();
        }
    }

    function check() {
        if (!root.settled || root.battery === null)
            return;
        var s = B.step(root.warned, root.percent, root.discharging);
        root.warned = s.warned;
        if (s.warn > 0)
            root.warn(s.warn);
    }

    function warn(lvl) {
        var w = B.warning(lvl, root.percent, root.battery ? root.battery.timeToEmpty : 0);
        Sounds.play(w.sound, 0);
        // The sound was played here: the notification asks the daemon not to play its own.
        notifier.command = ["notify-send", "--app-name=uQ", "--icon=battery-caution",
            "--urgency=" + w.urgency, "--hint=boolean:suppress-sound:true",
            "--hint=string:category:device", w.title, w.body];
        notifier.running = true;
    }

    onPercentChanged: root.check()
    onDischargingChanged: root.check()
    onOnBatteryChanged: {
        if (root.settled && root.battery !== null)
            Sounds.play(root.onBattery ? "power-unplug" : "power-plug", 1000);
    }
    onFullChanged: {
        if (root.settled && root.full && !root.onBattery)
            Sounds.play("battery-full", 60000);
    }

    Process {
        id: notifier
    }
}
