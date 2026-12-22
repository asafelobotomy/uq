.pragma library

// What an app says about itself for its bar tab (the bridge's `Badges` event): a count, how far a
// job has got, "look at me". Pure data in, data out.

// The entry of `badges` for an app, by its desktop id (any letter case, as apps are not careful),
// or null. `badges`: {"<desktop id>": {count, progress, urgent}}.
function badgeOf(badges, id) {
    if (!badges || typeof badges !== "object" || typeof id !== "string" || id === "")
        return null;
    var want = id.replace(/\.desktop$/, "").toLowerCase();
    for (var key in badges)
        if (key.replace(/\.desktop$/, "").toLowerCase() === want)
            return badges[key];
    return null;
}

// "" for none, "99+" past two digits.
function countText(badge) {
    var n = badge ? Number(badge.count) : 0;
    if (!(n > 0))
        return "";
    return n > 99 ? "99+" : String(Math.floor(n));
}

// 0 to 1, or -1 when the app has no job going.
function progressOf(badge) {
    var p = badge && badge.progress !== undefined ? Number(badge.progress) : -1;
    return p >= 0 ? Math.min(1, p) : -1;
}

// What a screen reader adds to the tab's name.
function spoken(badge) {
    var out = "", n = countText(badge), p = progressOf(badge);
    if (n !== "")
        out += ", " + n + " new";
    if (p >= 0)
        out += ", " + Math.round(p * 100) + "% done";
    return out;
}

// Ids whose app started asking for attention since `before`.
function newlyUrgent(before, now) {
    var out = [];
    for (var id in now || {}) {
        var was = badgeOf(before, id);
        if (now[id] && now[id].urgent === true && !(was && was.urgent === true))
            out.push(id);
    }
    return out;
}
