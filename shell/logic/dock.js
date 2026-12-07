.pragma library

// Merged dock model: pinned apps in pin order, then running unpinned apps in first-seen order.
// toplevels: [{address, cls, title, workspace, minimised, monitor}]
// lookup(cls) -> desktop id | null; unknown classes become "class:<cls>".
//
// Pins may be written with or without ".desktop" ("x.desktop" from older settings, "x" from
// Quickshell), so ids are compared with sameApp but kept as written: an id that itself ends in
// ".desktop" (Quickshell's "org.telegram.desktop" for org.telegram.desktop.desktop) must not
// lose it, or Launch can't find its file.
function sameApp(a, b) {
    var x = String(a), y = String(b);
    return x === y || x + ".desktop" === y || y + ".desktop" === x;
}
function indexOfApp(ids, id) {
    for (var i = 0; i < ids.length; i++)
        if (sameApp(ids[i], id))
            return i;
    return -1;
}

function entries(pinned, toplevels, lookup) {
    var out = [];
    function get(id, isPinned) {
        var i = indexOfApp(out.map(function (e) { return e.id; }), id);
        if (i >= 0)
            return out[i];
        var e = { id: id, pinned: isPinned, windows: [], running: false };
        out.push(e);
        return e;
    }
    (pinned || []).forEach(function (id) { get(String(id), true); });
    (toplevels || []).forEach(function (t) {
        var cls = t && t.cls ? String(t.cls) : "";
        if (cls === "")
            return;
        var id = lookup(cls) || ("class:" + cls);
        get(String(id), false).windows.push(t.address);
    });
    out.forEach(function (e) { e.running = e.windows.length > 0; });
    return out;
}

var MAX_PINS = 32;

// Unresolved apps ("class:<cls>") have no desktop id, so they can be neither pinned nor launched.
function isClassId(id) {
    return String(id).indexOf("class:") === 0;
}
function canPin(entry) {
    return !!entry && !isClassId(entry.id);
}
// The desktop id to hand to Launch, or null when the entry must not be launched.
function launchId(entry) {
    return canPin(entry) ? String(entry.id) : null;
}
// Whether `id` is in `pins`, with or without ".desktop".
function isPinned(pins, id) {
    return indexOfApp(pins || [], id) >= 0;
}
// New pin list after toggling `id`, or null when the change must not be made (settings not
// loaded yet, unpinnable id, or the list is full). Result is de-duplicated by sameApp, keeping
// the first spelling of each.
function togglePin(pins, id, loaded) {
    if (!loaded || !Array.isArray(pins) || isClassId(id))
        return null;
    var out = [];
    pins.forEach(function (p) {
        if (indexOfApp(out, p) < 0)
            out.push(p);
    });
    var i = indexOfApp(out, id);
    if (i >= 0) {
        out.splice(i, 1);
        return out;
    }
    if (out.length >= MAX_PINS)
        return null;
    out.push(id);
    return out;
}

// The app menu island's apps: pinned apps with no window open anywhere, in pin order. An open
// app is on the Open windows island instead, and comes back here once all its windows close.
function launchers(entries) {
    return (entries || []).filter(function (e) { return e && e.pinned && !e.running; });
}
