.pragma library

// Which parts quick settings shows and in what order (the `quick.order` and `quick.hidden`
// settings). The ids are the ones uq-core knows (settings/surfaces.rs QUICK_PARTS). Pure data in,
// data out.

// Each tab's parts, in uQ's order.
var TABS = {
    sound: ["sound", "soundapps"],
    network: ["network", "vpn", "bluetooth"],
    display: ["brightness", "night", "theme"],
    system: ["power", "session", "shutdown", "profile"],
    apps: ["apps"]
};

var NAMES = {
    sound: "Output and input", soundapps: "App volumes", network: "Wi-Fi and network", vpn: "VPN",
    bluetooth: "Bluetooth", brightness: "Brightness", night: "Night light", theme: "Look",
    power: "Power", session: "Session", shutdown: "Shut down timer", profile: "Profiles",
    apps: "Tiles from apps"
};

function _list(v) {
    return Array.isArray(v) ? v : [];
}

// A tab's parts, first to last: moved ones in the person's order, the rest where uQ has them.
function partsOf(tab, order) {
    var all = TABS[tab] || [], moved = _list(order).filter(function (id) { return all.indexOf(id) >= 0; });
    return moved.concat(all.filter(function (id) { return moved.indexOf(id) < 0; }));
}

// The part's place in its tab, from 0.
function placeOf(id, order) {
    for (var tab in TABS)
        if (TABS[tab].indexOf(id) >= 0)
            return partsOf(tab, order).indexOf(id);
    return 0;
}

function isHidden(id, hidden) {
    return _list(hidden).indexOf(id) >= 0;
}

// The hidden list with `id` turned over.
function toggled(id, hidden) {
    var h = _list(hidden);
    return isHidden(id, h) ? h.filter(function (x) { return x !== id; }) : h.concat([id]);
}

// The order with `id` moved one place up (-1) or down (+1) in its tab; null when it can't go.
function moved(id, step, order) {
    for (var tab in TABS) {
        if (TABS[tab].indexOf(id) < 0)
            continue;
        var parts = partsOf(tab, order), at = parts.indexOf(id), to = at + step;
        if (to < 0 || to >= parts.length)
            return null;
        parts.splice(at, 1);
        parts.splice(to, 0, id);
        var others = _list(order).filter(function (x) { return parts.indexOf(x) < 0; });
        return others.concat(parts);
    }
    return null;
}

// {tab: true} for tabs whose every part is hidden, for quickui.shownTabs. While editing none is,
// so a hidden part can be brought back.
function emptyTabs(hidden, editing) {
    var out = {};
    if (editing)
        return out;
    for (var tab in TABS)
        if (TABS[tab].every(function (id) { return isHidden(id, hidden); }))
            out[tab] = true;
    return out;
}

function changed(order, hidden) {
    return _list(order).length > 0 || _list(hidden).length > 0;
}
