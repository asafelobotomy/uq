.pragma library

// Whether someone is capturing the screen, from Hyprland's "screencastv2" events ("<1|0>,<monitor|
// window|region>,<name>"). Hyprland sends the same ones for the pictures uQ itself takes of windows
// (overview, switcher, bar tabs, screen edge), so those are claimed first (core/OwnShot.qml) and
// left out here: otherwise uQ would hide its own pictures, and notifications with them.
//
// The name of a window is the title it had when uQ first took its picture, or when it last changed
// size, not the one it has now: so every title a window has had since then counts as its name.

// How long after a picture its last event may still arrive.
var LATE_MS = 3000;
// The most names kept for one window, and the part of a title that is compared (Hyprland cuts long
// events off, and makes line breaks spaces).
var NAMES = 500;
var NAME_CHARS = 200;

function start() {
    return { on: {}, own: Object.create(null) };
}

function nameOf(title) {
    return String(title).slice(0, NAME_CHARS).replace(/\n/g, " ");
}

// The windows uQ took a picture of, by address, without those that closed a while ago; `address`
// (when given) as `win`.
function put(state, now, address, win) {
    var own = Object.create(null);
    for (var a in state.own)
        if (!state.own[a].gone || now < state.own[a].gone)
            own[a] = state.own[a];
    if (address !== undefined)
        own[address] = win;
    return { on: state.on, own: own };
}

// `win` with `title` among its names. The first is the last one Hyprland used, so it stays.
function named(win, title) {
    var name = nameOf(title);
    if (win.names.indexOf(name) >= 0)
        return win;
    var names = win.names.concat([name]);
    if (names.length > NAMES)
        names.splice(1, 1);
    return Object.assign({}, win, { names: names });
}

// uQ starts (`taking`) or stops taking a picture of the window at `address`, now called `title`.
function claim(state, address, title, taking, now) {
    var was = state.own[address];
    if (!was || (was.gone && taking)) {
        if (!taking)
            return state;
        was = { names: [], takers: 0, told: false, until: 0, gone: 0 };
    }
    var takers = Math.max(0, was.takers + (taking ? 1 : -1));
    var win = Object.assign({}, taking ? named(was, title) : was, { takers: takers, until: takers > 0 ? 0 : now + LATE_MS });
    return put(state, now, address, win);
}

// The window at `address` is called `title` from now on.
function titled(state, address, title, now) {
    var win = state.own[address];
    return win ? put(state, now, address, named(win, title)) : state;
}

// The window at `address` closed: the end of its picture may still come.
function closed(state, address, now) {
    var win = state.own[address];
    return win ? put(state, now, address, Object.assign({}, win, { gone: now + LATE_MS })) : state;
}

// One event. Hyprland tells of uQ's pictures of one window once, however many there are, so a
// second start for a window it already told of is someone else's.
function event(state, data, now) {
    var m = /^([01]),([^,]*),?([\s\S]*)$/.exec(String(data));
    if (!m)
        return state;
    var started = m[1] === "1", name = nameOf(m[3]);
    if (m[2] === "window") {
        for (var a in state.own) {
            var win = state.own[a], at = win.names.indexOf(name);
            if (at < 0 || win.told === started || (started && win.takers === 0 && now >= win.until))
                continue;
            var names = [name].concat(win.names.slice(0, at), win.names.slice(at + 1));
            return put(state, now, a, Object.assign({}, win, { names: names, told: started }));
        }
    }
    var on = {};
    for (var kind in state.on)
        on[kind] = state.on[kind];
    on[m[2]] = started;
    return { on: on, own: state.own };
}

function sharing(state) {
    for (var kind in state.on)
        if (state.on[kind])
            return true;
    return false;
}
