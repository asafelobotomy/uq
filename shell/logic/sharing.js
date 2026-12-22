.pragma library

// Whether someone is capturing the screen, from Hyprland's "screencastv2" events ("<1|0>,<monitor|
// window|region>,<name>"). Hyprland sends the same ones for the pictures uQ itself takes of windows
// (overview, switcher, bar tabs, screen edge), so those are claimed first (core/OwnShot.qml) and
// left out here: otherwise uQ would hide its own pictures, and notifications with them.

// How long after a picture its last event may still arrive.
var LATE_MS = 3000;

function start() {
    return { on: {}, own: Object.create(null) };
}

// The claims still worth keeping at `now`.
function current(own, now) {
    var out = Object.create(null); // titles are anything, "toString" too
    for (var title in own)
        if (own[title].takers > 0 || now < own[title].until)
            out[title] = own[title];
    return out;
}

// uQ starts (`taking`) or stops taking a picture of the window called `title`.
function claim(state, title, taking, now) {
    var own = current(state.own, now), was = own[title] || { takers: 0, told: 0, until: 0 };
    var takers = Math.max(0, was.takers + (taking ? 1 : -1));
    own[title] = { takers: takers, told: was.told, until: takers > 0 ? 0 : now + LATE_MS };
    return { on: state.on, own: own };
}

// One event. A second start for a window uQ is already known to take is someone else's.
function event(state, data, now) {
    var m = /^([01]),([^,]*),?([\s\S]*)$/.exec(String(data));
    if (!m)
        return state;
    var started = m[1] === "1", own = current(state.own, now), mine = m[2] === "window" ? own[m[3]] : undefined;
    if (mine && (started ? mine.told < Math.max(1, mine.takers) : mine.told > 0)) {
        own[m[3]] = { takers: mine.takers, told: mine.told + (started ? 1 : -1), until: mine.until };
        return { on: state.on, own: own };
    }
    var on = {};
    for (var kind in state.on)
        on[kind] = state.on[kind];
    on[m[2]] = started;
    return { on: on, own: own };
}

function sharing(state) {
    for (var kind in state.on)
        if (state.on[kind])
            return true;
    return false;
}
