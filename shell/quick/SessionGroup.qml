pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../core"
import "../session"
import "../logic/power.js" as P

// Quick settings, System tab: Lock, Sleep, Log out, Restart and Shut down. Lock, Sleep and Log
// out run at once, as they do in the power menu; Restart and Shut down hand over to the power
// menu's countdown (30 s, with Cancel), so nothing here can turn the computer off on one click.
ColumnLayout {
    id: root

    // The screen quick settings is on: the power menu's countdown opens there.
    property var screen: null

    readonly property var actions: [
        { id: "lock", label: "Lock" },
        { id: "suspend", label: "Sleep" },
        { id: "logout", label: "Log out" },
        { id: "reboot", label: "Restart" },
        { id: "poweroff", label: "Shut down" }
    ]

    spacing: Theme.gapIn * 2
    enabled: !Bridge.locked

    function run(action) {
        if (Bridge.locked || P.ACTIONS.indexOf(action) < 0)
            return;
        if (P.needsConfirm(action)) {
            Surfaces.toggle("powermenu", root.screen, null, action);
            return;
        }
        Surfaces.close();
        if (action === "lock")
            Session.lock();
        else
            Bridge.call("Power", [action]).catch(function (e) {
                console.warn("uq[POWER-001] Power " + action + " failed: " + e);
            });
    }

    UqText {
        text: "Session"
        color: Theme.textMuted
        font.bold: true
    }

    Flow {
        Layout.fillWidth: true
        spacing: Theme.gapIn

        Repeater {
            model: root.actions
            delegate: Rectangle {
                id: chip
                required property var modelData
                objectName: "session-" + modelData.id
                implicitWidth: chipLabel.implicitWidth + Theme.gapIn * 4
                implicitHeight: 28
                radius: Theme.radiusControl
                color: chipMouse.containsMouse ? Theme.overlay : Theme.surfaceAlt
                Behavior on color { ColorAnimation { duration: Motion.fast } }
                activeFocusOnTab: true
                border.color: Theme.accent
                border.width: activeFocus ? 1 : 0
                Accessible.role: Accessible.Button
                Accessible.name: modelData.label
                Accessible.onPressAction: root.run(chip.modelData.id)
                Keys.onSpacePressed: root.run(chip.modelData.id)
                Keys.onReturnPressed: root.run(chip.modelData.id)

                UqText {
                    id: chipLabel
                    anchors.centerIn: parent
                    text: chip.modelData.label
                }
                MouseArea {
                    id: chipMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: root.run(chip.modelData.id)
                }
            }
        }
    }
}
