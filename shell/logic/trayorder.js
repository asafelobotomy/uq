.pragma library

// The order of other apps' icons on the bar as the user dragged them (shell.bar.options.tray.order):
// one list of keys for the Tray island and the Status island alike, "w:<widget id>" for a widget
// and "t:<StatusNotifierItem id>" for a tray icon. Pure: no Quickshell imports.

var MAX = 64;   // entries kept (crates/uq-core MAX_TRAY_ORDER)

function widgetKey(id) {
    return "w:" + String(id);
}

// A tray item's key; "" for one without an id (it can't be placed, it keeps its own order).
function trayKey(item) {
    var id = item && item.id !== undefined && item.id !== null ? String(item.id) : "";
    return id.length > 0 && id.length <= 120 && !/[\u0000-\u001f\u007f]/.test(id) ? "t:" + id : "";
}

// `list` (any array-like) sorted by where each entry's key (keyOf) stands in `order`: listed
// ones first, in the order's order, the rest after them as they came. Stable.
function sorted(list, keyOf, order) {
    var o = order || [];
    var rank = {};
    for (var i = 0; i < o.length; i++)
        if (rank[o[i]] === undefined)
            rank[o[i]] = i;
    var tagged = [];
    for (var j = 0; list && j < list.length; j++) {
        var k = keyOf(list[j]);
        tagged.push({ v: list[j], r: k !== "" && rank[k] !== undefined ? rank[k] : o.length, at: j });
    }
    tagged.sort(function (a, b) { return a.r !== b.r ? a.r - b.r : a.at - b.at; });
    return tagged.map(function (t) { return t.v; });
}

// How many places an icon dragged `dx` pixels moves, icons `step` pixels apart, kept within
// `from` (its place) and `count` (how many there are).
function steps(dx, step, from, count) {
    var s = step > 0 ? Math.round(dx / step) : 0;
    return Math.max(-from, Math.min(count - 1 - from, s));
}

// The new order after a drag. `keys`: every icon of the dragged group in the order they stand
// now (hidden ones too); `shown`: the indices into `keys` of the icons on screen, left to right;
// the icon at `shown[from]` moves `by` places among them. Hidden icons keep their places; keys
// of the old `order` that aren't in `keys` (the other group, apps that aren't running) follow.
// Null when nothing moves.
function moved(order, keys, shown, from, by) {
    if (!keys || !shown || from < 0 || from >= shown.length)
        return null;
    var to = Math.max(0, Math.min(shown.length - 1, from + by));
    if (to === from)
        return null;
    var on = shown.map(function (p) { return keys[p]; });
    var k = on.splice(from, 1)[0];
    on.splice(to, 0, k);
    var all = keys.slice();
    for (var i = 0; i < shown.length; i++)
        all[shown[i]] = on[i];
    var out = [];
    function put(x) {
        if (typeof x === "string" && x !== "" && out.indexOf(x) < 0)
            out.push(x);
    }
    all.forEach(put);
    (order || []).forEach(put);
    return out.slice(0, MAX);
}
