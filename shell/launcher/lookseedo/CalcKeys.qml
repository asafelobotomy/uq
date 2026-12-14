// The calculator panel's keys: which one is lit (a key typed on the keyboard, or one clicked),
// and what a click does to the search field. The sum itself is the bridge's (calc.rs).
import QtQuick
import "../../logic/calcpad.js" as CP

QtObject {
    id: keys
    // Passed in from LookSeeDo.qml.
    property var root
    property var field

    // The key lit up now ("" for none): it flashes for `litFor` ms.
    property string lit: ""
    readonly property int litFor: 180
    // The calculator row of the results shown, or null: the panel is up.
    readonly property var row: root && root.pinSlot < 0 ? CP.row(root.sections) : null

    property Timer litTimer: Timer {
        interval: keys.litFor
        onTriggered: keys.lit = ""
    }

    function light(id) {
        if (!id)
            return;
        lit = id;
        litTimer.restart();
    }

    // A key press in the field, before the field takes it.
    function keyed(event) {
        if (row === null)
            return;
        var name = event.key === Qt.Key_Backspace ? "Backspace"
            : (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) ? "Enter" : "";
        light(CP.keyFor(event.text, name));
    }

    // The field's text changed by typing: a function's name just finished lights its key.
    function edited(before, after) {
        if (row !== null)
            light(CP.wordKey(before, after));
    }

    // A click on key `id`.
    function press(id) {
        var r = CP.press(id, field.text, field.cursorPosition, row ? row.title : "");
        light(id);
        field.forceActiveFocus();
        if (r === null)
            return;
        field.text = r.text;
        field.cursorPosition = r.cursor;
        root.edited(field.text);
    }
}
