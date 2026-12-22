pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../../../core"
import "../../../logic/failure.js" as F
import "../../../logic/timers.js" as T

// Timers and alarms in the clock's popup: three common lengths, a field that takes "20 min
// pasta" or "7:30 weekdays", and the ones that are set, with pause and remove. One that rings
// has Stop and "+5 min" here too, for the keyboard.
ColumnLayout {
    id: root

    property bool h24: true
    property string problem: ""
    spacing: Theme.gapIn

    function add(text) {
        if (String(text).trim() === "")
            return;
        root.problem = "";
        Timers.add(text).then(function () {
            field.text = "";
        }).catch(function (e) {
            root.problem = F.failureText("Couldn't set it", e);
        });
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Theme.gapIn
        UqText {
            Layout.fillWidth: true
            text: "Timers and alarms"
            baseBold: true
        }
        Repeater {
            model: [5, 10, 25]
            delegate: UqChip {
                required property int modelData
                objectName: "quick" + modelData
                label: modelData + " min"
                said: "Start a " + modelData + " minute timer"
                onActivated: root.add("timer " + modelData + " min")
            }
        }
    }
    UqInput {
        id: field
        objectName: "timerField"
        Layout.fillWidth: true
        placeholder: "20 min pasta, or 7:30 weekdays"
        Accessible.name: "A timer's length or an alarm's time, and its name"
        onEdited: root.problem = ""
        onAccepted: root.add(field.text)
    }
    ErrorLine {
        Layout.fillWidth: true
        visible: root.problem !== ""
        text: root.problem
    }

    Repeater {
        // More than these make the popup too tall; the rest are in `uqctl timer`.
        model: T.ordered(Timers.all).slice(0, 6)
        delegate: RowLayout {
            id: row
            objectName: "timerRow"
            required property var modelData
            readonly property bool timer: T.isTimer(modelData)
            readonly property bool rings: modelData.ringing === true
            readonly property bool held: timer ? typeof modelData.paused === "number" : modelData.off === true
            Layout.fillWidth: true
            spacing: Theme.gapIn

            UqText {
                Layout.preferredWidth: Theme.fontSize * 5
                text: row.timer ? T.countdown(T.left(row.modelData, Timers.now)) : T.clock(row.modelData.time, root.h24)
                color: row.rings ? Theme.accent : row.held ? Theme.textMuted : Theme.text
                baseBold: !row.held
            }
            UqText {
                Layout.fillWidth: true
                text: {
                    var detail = T.detail(row.modelData);
                    return T.title(row.modelData) + (detail !== "" ? " (" + detail.toLowerCase() + ")" : "");
                }
                elide: Text.ElideRight
                color: row.held ? Theme.textMuted : Theme.text
            }
            UqChip {
                visible: row.rings
                label: "+5 min"
                said: "5 more minutes for " + T.title(row.modelData)
                onActivated: Timers.change(row.modelData.id, "snooze")
            }
            UqChip {
                objectName: "hold"
                label: row.rings ? "Stop" : row.held ? (row.timer ? "Go on" : "Turn on") : (row.timer ? "Pause" : "Turn off")
                said: label + " " + T.title(row.modelData)
                onActivated: Timers.change(row.modelData.id, row.rings ? "stop" : "toggle")
            }
            UqChip {
                objectName: "remove"
                visible: !row.rings
                label: "✕"
                said: "Remove " + T.title(row.modelData)
                onActivated: Timers.change(row.modelData.id, "remove")
            }
        }
    }
}
