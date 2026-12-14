pragma ComponentBehavior: Bound
import QtQuick
import "../core"
import "../logic/osk.js" as K
import "../logic/authkeys.js" as A

// The lock and login screens' on-screen keyboard: keys drawn under the card that type straight
// into the field last focused (one of `fields`). Mouse or touch: press the keys, the field keeps
// the keyboard focus. Keyboard or controller: Down from the field (or the controller's X) moves
// the focus onto the keys; arrows move the highlight, Enter or Space presses it, Esc puts the
// keyboard away and returns to the field. A key typed on a real keyboard meanwhile still types.
// Plain QtQuick, so qmltestrunner drives it.
FocusScope {
    id: keys

    // The text fields it may type into (UqInput / PasswordField), the first one by default.
    property var fields: []
    property Item field: fields.length > 0 ? fields[0] : null
    property bool open: false
    // Opened by the controller's "a text field took the keyboard" (uqpad osk_auto).
    property bool auto: false
    // Put away by hand while this field had it: an automatic show waits for another field.
    property bool dismissed: false
    property bool signs: false
    property int shift: 0
    property var cursor: ({ row: 2, col: 4 })
    readonly property var layout: A.rows({ signs: signs, shift: shift })
    readonly property real unit: Math.floor(width / A.UNITS)

    visible: open
    implicitHeight: open ? layout.length * unit + Theme.gapIn : 0

    function show(takeFocus) {
        open = true;
        if (takeFocus)
            keys.forceActiveFocus();
    }
    function hide() {
        var had = keys.activeFocus;
        open = false;
        auto = false;
        shift = 0;
        signs = false;
        if (had && field)
            field.forceActiveFocus();
    }
    function toggle() {
        if (open) {
            dismissed = true;
            hide();
        } else {
            dismissed = false;
            show(true);
        }
    }
    // uqpad's verbs, as the lock and the greeter pass them on (auth/AuthPad.qml).
    function padEvent(verb) {
        if (verb === "toggle")
            toggle();
        else if (verb === "close")
            hide();
        else if (verb === "auto-show") {
            if (A.autoOpens(open, dismissed)) {
                show(false);
                auto = true;
            }
        } else if (verb === "auto-hide") {
            // Moving onto the keys takes the focus from the field; that is not the field going.
            if (auto && !keys.activeFocus)
                hide();
        }
    }

    function press(key) {
        if (!field)
            return;
        var r = A.press(key, field.text, field.cursorPosition, { signs: signs, shift: shift },
                        field.maximumLength);
        signs = r.state.signs;
        shift = r.state.shift;
        if (r.text !== field.text)
            field.text = r.text;
        field.cursorPosition = r.pos;
        if (r.accept) {
            var stay = keys.activeFocus;
            field.accepted();
            // The field's own Enter may move the focus on (user name → password): stay on the
            // keys, typing into wherever it went.
            if (stay && open)
                Qt.callLater(keys.forceActiveFocus);
        }
    }

    // Follow the focus: whichever of `fields` last had it is the one typed into.
    Connections {
        target: keys.Window.window
        ignoreUnknownSignals: true
        function onActiveFocusItemChanged() {
            for (var it = keys.Window.activeFocusItem; it; it = it.parent) {
                if (keys.fields.indexOf(it) >= 0) {
                    if (keys.field !== it)
                        keys.dismissed = false;
                    keys.field = it;
                    return;
                }
            }
        }
    }

    Keys.onPressed: event => {
        var dir = ({ [Qt.Key_Left]: "left", [Qt.Key_Right]: "right", [Qt.Key_Up]: "up",
                     [Qt.Key_Down]: "down" })[event.key];
        if (dir) {
            cursor = K.move(layout, cursor, dir);
        } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
            press(K.at(layout, cursor));
        } else if (event.key === Qt.Key_Escape) {
            dismissed = true;
            hide();
        } else if (event.key === Qt.Key_Backspace) {
            press({ kind: "edit", key: "bksp" });
        } else if (A.typed(event.text, event.modifiers)) {
            press({ kind: "char", key: event.text });
        } else {
            return;
        }
        event.accepted = true;
    }

    Column {
        y: Theme.gapIn / 2
        spacing: 0
        Repeater {
            model: keys.layout
            delegate: Row {
                id: line
                required property var modelData
                required property int index
                Repeater {
                    model: line.modelData
                    delegate: Item {
                        id: cell
                        required property var modelData
                        required property int index
                        readonly property bool current: keys.activeFocus && keys.cursor.row === line.index
                            && keys.cursor.col === index
                        readonly property bool lit: (modelData.kind === "shift" && keys.shift > 0)
                        width: Math.round(modelData.w * keys.unit)
                        height: keys.unit
                        Accessible.role: Accessible.Button
                        Accessible.name: modelData.key === " " ? "Space" : (modelData.id === "bksp" ? "Backspace"
                            : (modelData.id === "enter" ? "Enter" : (modelData.id === "shift" ? "Shift"
                            : modelData.label)))
                        Accessible.onPressAction: keys.press(modelData)
                        UqPick {
                            id: face
                            anchors.fill: parent
                            anchors.margins: Theme.gapIn / 2
                            hovered: tap.containsMouse
                            focused: cell.current
                            selected: tap.pressed || cell.lit
                            rest: Theme.surfaceAlt
                            UqText {
                                anchors.centerIn: parent
                                text: cell.modelData.label
                                color: face.ink
                                baseSize: Math.round(keys.unit * (cell.modelData.label.length > 1 ? 0.26 : 0.36))
                            }
                        }
                        // uq-nav: a key of the keyboard itself; the arrows and Enter reach it.
                        MouseArea {
                            id: tap
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: {
                                keys.cursor = { row: line.index, col: cell.index };
                                keys.press(cell.modelData);
                            }
                        }
                    }
                }
            }
        }
    }
}
