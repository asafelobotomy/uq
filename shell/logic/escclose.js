.pragma library
.import "worksort.js" as Sort

// Esc closes popup windows (shell/windows/WindowButtons.qml, shell.esc_close). Hyprland's Escape
// bind (crates/uq-core/src/lua/esc.lua) leaves the key to the app and, when the window with the
// keyboard is a popup (a dialog, or another window of an app that already has one), posts the
// custom event "uq-esc:<address>". The app gets a moment to close the popup itself; one it leaves
// open is closed by a second Esc ("twice", the default: a hint asks for it), at once ("once"), or
// never ("off"). A second Esc that comes while the popup is still open always reaches the app as
// well, so nothing an app does with Esc is taken away. Pure, so tests/qml/tst_escclose.qml covers it.

var EVENT = "uq-esc:";
// How long the app has to close the popup itself (ms).
var WAIT = 250;
// How long a second Esc closes it after the hint shows (ms).
var AGAIN = 1500;
var MODES = ["twice", "once", "off"];

function mode(shell) {
    var m = shell ? shell.esc_close : undefined;
    return MODES.indexOf(m) >= 0 ? m : "twice";
}

// The popup's address from a Hyprland event, or null for any other event.
function address(name, data) {
    if (name !== "custom")
        return null;
    var d = String(data === undefined || data === null ? "" : data);
    if (d.indexOf(EVENT) !== 0)
        return null;
    return Sort.normAddr(d.slice(EVENT.length));
}

// No popup waiting for its second Esc.
function idle() {
    return { armed: "", until: 0 };
}

// Esc on popup `addr` at `now` (ms): "close" it now (its second Esc), "wait" to see whether the
// app closes it, or "none". Returns { action, state }.
function press(state, addr, now, m) {
    if (m === "off" || !addr)
        return { action: "none", state: idle() };
    if (m === "twice" && state && state.armed === addr && now <= state.until)
        return { action: "close", state: idle() };
    return { action: "wait", state: state && state.armed === addr ? idle() : (state || idle()) };
}

// The wait is over: the popup `open` or gone. "close" it, show the "hint" (and wait for a second
// Esc until state.until), or "none".
function settle(state, addr, open, now, m) {
    if (!open || m === "off")
        return { action: "none", state: state && state.armed === addr ? idle() : (state || idle()) };
    if (m === "once")
        return { action: "close", state: idle() };
    return { action: "hint", state: { armed: addr, until: now + AGAIN } };
}
