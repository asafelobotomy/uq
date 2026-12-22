.pragma library

// Pure helpers for the Controller page (tested with Node).

// The first problem in a command's result, or "" when it worked or was cancelled.
function problemOf(result) {
    if (!result || result.cancelled)
        return "";
    if (result.error)
        return String(result.error);
    return "";
}

// One or two sentences from `uqctl pad status --json`.
function describe(status) {
    if (!status)
        return "Controller support isn't running.";
    var pads = Array.isArray(status.pads) ? status.pads : [];
    var who = pads.length === 0 ? "No controller connected."
        : (pads.length === 1 ? "Connected: " + pads[0] + "." : "Connected: " + pads.join(", ") + ".");
    if (pads.length === 0)
        return who + " Plug one in or pair it over Bluetooth and it works at once.";
    if (!status.paused)
        return who + " It is driving the desktop.";
    if (status.why === "off")
        return who + " Controller control is switched off.";
    if (status.why === "game")
        return who + " Left to the game that has focus.";
    return who + " Paused.";
}

// Whether the Pause button should offer to resume.
function pausedByHand(status) {
    return !!status && status.paused === true && status.why === "you";
}

// A class list as shown: sorted, no repeats ignoring case.
function classes(list) {
    var seen = {}, out = [];
    (Array.isArray(list) ? list : []).forEach(function (a) {
        var k = String(a).toLowerCase();
        if (!seen[k]) {
            seen[k] = true;
            out.push(String(a));
        }
    });
    out.sort(function (a, b) { return a.toLowerCase() < b.toLowerCase() ? -1 : 1; });
    return out;
}

// Whether `name` may be passed to the list commands (the same rule as page.toml).
function validClass(name) {
    return /^[A-Za-z0-9][A-Za-z0-9._ -]{0,127}$/.test(String(name).trim());
}

// A slider's number as the `set` command takes it: two decimals, no exponent.
function number(v) {
    return (Math.round(Number(v) * 100) / 100).toFixed(2);
}

var CONFIRM = ["auto", "south", "east"];
var CONFIRM_LABELS = ["Automatic (B on Nintendo pads, A on others)", "The bottom button (A on Xbox, Cross)",
    "The right button (B on Xbox, Circle, A on Nintendo)"];

function confirmIndex(config) {
    var i = CONFIRM.indexOf(config ? config.confirm : "auto");
    return i < 0 ? 0 : i;
}

var OSK_AUTO = ["off", "pad", "always"];
var OSK_AUTO_LABELS = ["Never", "When a text field gets focus while you use a controller",
    "Whenever a text field gets focus"];

function oskAutoIndex(config) {
    var i = OSK_AUTO.indexOf(config && config.osk_auto ? config.osk_auto : "pad");
    return i < 0 ? 1 : i;
}

// The button reference, as [title, [[buttons, what], …]] groups.
var BUTTONS = [
    ["On the desktop", [
        ["D-pad", "Arrow keys"],
        ["A / B", "Enter / Escape"],
        ["X", "On-screen keyboard"],
        ["Y", "look=see>do_"],
        ["L1 / R1", "Previous / next field"],
        ["Right stick", "Pointer"],
        ["R2 / L2", "Click / right click (hold R2 to drag)"],
        ["Left stick", "Scroll"],
        ["Start", "App menu"],
        ["Left stick click", "uqRadial: hold, point a stick at a shortcut and let go; or tap, aim, press A"],
        ["Select", "Walk the bar: left and right step along it, A clicks, B leaves"],
        ["In a popup", "D-pad steps over what is in it, A clicks, B closes; left and right change a slider"]
    ]],
    ["Hold Select", [
        ["D-pad", "Focus the window on that side"],
        ["Left stick", "Move the window that way"],
        ["A / B", "Maximise / close the window"],
        ["X / Y", "Float the window / next layout"],
        ["L1 / R1", "Previous / next workspace"],
        ["L2 / R2", "Send the window to the previous / next workspace"],
        ["Start", "Power menu"],
        ["Stick clicks", "Left: notifications. Right: quick settings"]
    ]],
    ["With the on-screen keyboard up", [
        ["D-pad", "Move over the keys"],
        ["A / B", "Type the key / close the keyboard"],
        ["X / Y", "Backspace / Space"],
        ["L2 (hold)", "Shift"],
        ["Start", "Enter"],
        ["L1 / R1", "Move the text cursor"],
        ["Right stick click", "Letters / signs"]
    ]],
    ["Anywhere", [
        ["Both stick clicks, held", "Pause or resume the controller"]
    ]]
];

// uqRadial (`uqctl pad radial list --json`): the ring, the actions and apps not on it yet, and
// whether there is room for another.
function radialRing(listing) {
    return listing && Array.isArray(listing.ring) ? listing.ring : [];
}

function radialFree(listing, key) {
    var on = {};
    radialRing(listing).forEach(function (it) { on[it.id] = true; });
    var list = listing && Array.isArray(listing[key]) ? listing[key] : [];
    return list.filter(function (it) { return !on[it.id]; });
}

function radialFull(listing) {
    return !!listing && radialRing(listing).length >= (listing.max || 12);
}

// Where slot i sits, in words: the ring runs clockwise from the top.
function radialWhere(i, count) {
    if (count <= 0)
        return "";
    var names = ["top", "top right", "right", "bottom right", "bottom", "bottom left", "left", "top left"];
    var a = (i * 360 / count) % 360;
    return names[Math.round(a / 45) % 8];
}

// Whether a command can go on the ring (page.toml's pattern for cmd: items).
function validCommand(text) {
    var t = String(text).trim();
    return t.length > 0 && t.length <= 508 && t.indexOf("\n") < 0;
}

// The settings that aren't at their default, {settingId: the default in words}, from the
// `defaults` the config comes with (none from an older uqctl).
function changed(config) {
    var out = {}, d = config && config.defaults;
    if (!d)
        return out;
    function row(id, now, normal, words) {
        if (now !== undefined && normal !== undefined && now !== normal)
            out[id] = words !== undefined ? words : normal === true ? "On" : normal === false ? "Off" : String(normal);
    }
    ["enabled", "pause_in_games"].forEach(function (k) { row(k, config[k], d[k]); });
    ["pointer_speed", "scroll_speed", "deadzone"].forEach(function (k) {
        row(k, number(config[k]), number(d[k]), String(Number(number(d[k]))));
    });
    row("confirm", config.confirm, d.confirm, CONFIRM_LABELS[confirmIndex(d)]);
    row("osk_auto", config.osk_auto, d.osk_auto, OSK_AUTO_LABELS[oskAutoIndex(d)]);
    row("radial", JSON.stringify(config.radial), JSON.stringify(d.radial), "");
    return out;
}

// What `set` takes to put setting `id` back.
function defaultOf(config, id) {
    var v = config.defaults[id];
    return typeof v === "number" ? number(v) : v;
}
