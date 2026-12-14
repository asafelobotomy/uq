pragma Singleton
import QtQuick
import "../core"
import "../logic/osk.js" as K

// The on-screen keyboard's state: open or not, which layer, Shift and the held modifiers, the
// key the controller has highlighted, and where the card floats. Osk.qml draws it; the bar's
// keyboard button, the shortcut, the shell IPC and the controller (through PadLink) change it.
// Pure QML, so it loads under qmltestrunner.
QtObject {
    id: root

    property bool open: false
    property bool signs: false
    // 0 off, 1 for the next character, 2 locked.
    property int shift: 0
    // The controller's Shift trigger is held: capitals for as long as it is.
    property bool padShift: false
    readonly property int shiftNow: shift > 0 ? shift : (padShift ? 2 : 0)
    // "ctrl" | "alt" | "super" waiting for the next key.
    property var mods: []
    // The key the controller is on. Shown only once the controller has moved it.
    property var cursor: ({ row: 2, col: 5 })
    property bool cursorShown: false
    // The id of the key held down now (by the controller or the pointer), or "".
    property string held: ""
    // The card's top-left corner on its screen, or -1 until it has been dragged (then it sits
    // centred above the bottom edge).
    property real posX: -1
    property real posY: -1
    // Locked while the session is: the lock screen has the keyboard to itself.
    property bool locked: false
    // Up because a text field took the keyboard (uqpad's osk_auto); it goes when the field does.
    property bool auto: false

    // Settings › Accessibility › On-screen keyboard: up now and at every login. Closing it
    // (its own button, the controller, the Control Center) only puts it away for now.
    property var values: Settings.values
    readonly property bool wanted: !!(values && values.a11y && values.a11y.screen_keyboard === true)
    onWantedChanged: {
        if (wanted)
            show();
        else
            hide();
    }

    readonly property var layout: K.rows({ signs: signs, shift: shiftNow })

    function show() {
        if (!locked)
            open = true;
    }
    function hide() {
        release();
        auto = false;
        open = false;
    }
    function toggle() {
        if (open)
            hide();
        else
            show();
    }
    onOpenChanged: {
        PadLink.send({ cmd: "osk", open: open });
        if (!open) {
            cursorShown = false;
            padShift = false;
            shift = 0;
            mods = [];
        }
    }

    // A key goes down: modifiers and layers change state at once, the rest is sent to uqpad as
    // a key held until release() (so a held key repeats as on a real keyboard).
    function press(key) {
        if (!key)
            return;
        release();
        var r = K.press(key, { signs: signs, shift: shiftNow, mods: mods });
        if (r.send !== null) {
            r.send.state = "down";
            PadLink.send(r.send);
            root._down = r.send;
            root.held = key.id;
            // Shift and the modifiers let go when the key comes up, so the capital stays lit
            // while it is held.
            root._after = r.state;
        } else {
            root._apply(r.state);
        }
    }
    function release() {
        if (root._down === null)
            return;
        var up = { cmd: "key", key: root._down.key, mods: root._down.mods, state: "up" };
        PadLink.send(up);
        root._down = null;
        root.held = "";
        if (root._after !== null)
            root._apply(root._after);
        root._after = null;
    }
    property var _down: null
    property var _after: null
    function _apply(s) {
        root.signs = s.signs;
        // The trigger's Shift is not the keyboard's own: letting a key go never locks it on.
        if (!(root.padShift && root.shift === 0))
            root.shift = s.shift;
        root.mods = s.mods;
    }

    // The controller: move the highlight, press what it is on, switch layers.
    function nav(dir) {
        if (!cursorShown) {
            cursorShown = true;
            return;
        }
        cursor = K.move(layout, cursor, dir);
    }
    function pressCursor() {
        cursorShown = true;
        press(K.at(layout, cursor));
    }
    function flipLayer() {
        signs = !signs;
    }

    property Connections link: Connections {
        target: PadLink
        function onEvent(what, verb, dir) {
            if (what !== "osk")
                return;
            if (verb === "toggle")
                root.toggle();
            else if (verb === "close")
                root.hide();
            else if (verb === "auto-show") {
                if (!root.open) {
                    root.show();
                    root.auto = root.open;
                }
            } else if (verb === "auto-hide") {
                if (root.auto)
                    root.hide();
            }
            else if (!root.open)
                return;
            else if (verb === "nav")
                root.nav(dir);
            else if (verb === "press")
                root.pressCursor();
            else if (verb === "release")
                root.release();
            else if (verb === "layer")
                root.flipLayer();
            else if (verb === "shift")
                root.padShift = dir === "on";
        }
        // uqpad restarted: tell it again whether the keyboard is up.
        function onConnectedChanged() {
            if (PadLink.connected && root.open)
                PadLink.send({ cmd: "osk", open: true });
        }
    }
}
