import QtQuick
import QtQuick.Layouts
import "../core"
import "../logic/night.js" as N

// Quick settings: the night light (warm colours in the evening). The switch and the warmth are
// uqd settings (night.enabled, night.temperature); uqd drives hyprsunset from them. The hours
// are chosen in Settings › Displays › Night light.
ColumnLayout {
    id: root

    readonly property var night: N.values(Settings.values ? Settings.values.night : undefined)
    readonly property bool hasPlace: !!(Settings.values && Settings.values.weather_location)
    // The last thing that went wrong, shown under the switch until the next change works.
    property string problem: ""

    spacing: Theme.gapIn * 2

    function save(key, value) {
        Bridge.call("SetSetting", [key, value]).then(function () {
            root.problem = "";
        }).catch(function (e) {
            root.problem = "Couldn't change the night light";
            console.warn("uq[QUICK-001] night light: " + e);
        });
    }

    ToggleRow {
        objectName: "nightLightToggle"
        label: "Night light"
        glyph: "🌙"
        on: root.night.enabled
        onToggled: root.save("night.enabled", !root.night.enabled)
    }

    RowLayout {
        Layout.fillWidth: true
        visible: root.night.enabled
        spacing: Theme.gapIn * 2

        UqText {
            Layout.preferredWidth: 28
            horizontalAlignment: Text.AlignHCenter
            text: "🔥"
            Accessible.ignored: true
        }
        QsSlider {
            id: warmth
            objectName: "nightLightWarmth"
            Layout.fillWidth: true
            value: N.warmth(root.night.temperature)
            Accessible.name: "Night light warmth"
            // Saved when the drag ends, so one drag is one change in the settings history.
            onDraggingChanged: if (!dragging) {
                var k = N.kelvin(dragValue);
                if (k !== root.night.temperature)
                    root.save("night.temperature", k);
            }
            onStepped: function (dir) {
                root.save("night.temperature", N.stepped(root.night.temperature, dir));
            }
        }
        UqText {
            Layout.preferredWidth: 52
            horizontalAlignment: Text.AlignRight
            text: (warmth.dragging ? N.kelvin(warmth.dragValue) : root.night.temperature) + " K"
            color: Theme.textMuted
        }
    }

    ErrorLine {
        Layout.fillWidth: true
        visible: root.night.enabled || root.problem !== ""
        text: root.problem !== "" ? root.problem : N.hours(root.night, root.hasPlace)
        color: root.problem !== "" ? Theme.error : Theme.textMuted
        wrapMode: Text.WordWrap
        copyText: root.problem
    }
}
