.pragma library

// Wallpaper rules and slideshow order (pure; Wallpaper.qml owns the state). A rule shows its own
// picture or folder while every condition it has holds: a time of day, a span of dates, days of
// the week, or a state of the desktop (dark or light theme, on battery or plugged in, Do not
// disturb). The first rule that matches wins; with none, the entry's own picture or folder shows.
// uqd checks the saved shape (crates/uq-core/src/settings/wallpaper/rules.rs).

var STATES = ["dark", "light", "battery", "plugged", "dnd"];

function minutesOf(hhmm) {
    var m = /^(\d\d):(\d\d)$/.exec(String(hhmm));
    if (!m)
        return -1;
    var h = Number(m[1]), mm = Number(m[2]);
    return h < 24 && mm < 60 ? h * 60 + mm : -1;
}

// "MM-DD" as month * 100 + day (so 12-31 is 1231), -1 when malformed.
function dayKey(mmdd) {
    var m = /^(\d\d)-(\d\d)$/.exec(String(mmdd));
    if (!m)
        return -1;
    var mo = Number(m[1]), d = Number(m[2]);
    return mo >= 1 && mo <= 12 && d >= 1 && d <= 31 ? mo * 100 + d : -1;
}

// `x` in [from, to) for times, [from, to] for days; both may wrap (from > to).
function inRange(x, from, to, inclusive) {
    if (from < 0 || to < 0)
        return false;
    var endOk = inclusive ? x <= to : x < to;
    if (from <= to)
        return x >= from && endOk;
    return x >= from || endOk;
}

// Monday 1 to Sunday 7, from a Date.
function isoDay(date) {
    var d = date.getDay();
    return d === 0 ? 7 : d;
}

function hasCondition(rule) {
    return !!rule && ((rule.time_from && rule.time_to) || (rule.date_from && rule.date_to)
        || (Array.isArray(rule.days) && rule.days.length > 0) || STATES.indexOf(rule.state) >= 0);
}

// Whether every condition of `rule` holds in `ctx` ({now: Date, dark, battery, dnd}).
// A rule with no condition (or one this uQ doesn't know) never matches.
function matches(rule, ctx) {
    if (!hasCondition(rule) || (rule.state !== undefined && rule.state !== null
            && STATES.indexOf(rule.state) < 0))
        return false;
    var now = ctx.now;
    if (rule.time_from && rule.time_to
            && !inRange(now.getHours() * 60 + now.getMinutes(), minutesOf(rule.time_from),
                minutesOf(rule.time_to), false))
        return false;
    if (rule.date_from && rule.date_to
            && !inRange((now.getMonth() + 1) * 100 + now.getDate(), dayKey(rule.date_from),
                dayKey(rule.date_to), true))
        return false;
    if (Array.isArray(rule.days) && rule.days.length > 0 && rule.days.indexOf(isoDay(now)) < 0)
        return false;
    switch (rule.state) {
    case "dark": return !!ctx.dark;
    case "light": return !ctx.dark;
    case "battery": return !!ctx.battery;
    case "plugged": return !ctx.battery;
    case "dnd": return !!ctx.dnd;
    default: return true;
    }
}

function str(v) {
    return typeof v === "string" ? v : "";
}

// What the entry shows now: {image, folder, rule} where rule is the matching rule's index or -1.
function activeTarget(entry, ctx) {
    var rules = entry && Array.isArray(entry.rules) ? entry.rules : [];
    for (var i = 0; i < rules.length; i++) {
        var r = rules[i];
        if (r && (str(r.image) !== "" || str(r.folder) !== "") && matches(r, ctx))
            return { image: str(r.folder) !== "" ? "" : str(r.image), folder: str(r.folder), rule: i };
    }
    return { image: entry ? str(entry.image) : "", folder: entry ? str(entry.folder) : "", rule: -1 };
}

// Whether any rule depends on the clock (so the layer looks again each minute).
function needsClock(entry) {
    var rules = entry && Array.isArray(entry.rules) ? entry.rules : [];
    for (var i = 0; i < rules.length; i++) {
        var r = rules[i] || {};
        if ((r.time_from && r.time_to) || (r.date_from && r.date_to)
                || (Array.isArray(r.days) && r.days.length > 0))
            return true;
    }
    return false;
}

function changesOn(entry, event) {
    return !!entry && Array.isArray(entry.change_on) && entry.change_on.indexOf(event) >= 0;
}

// --- order ---

// A small seeded generator (mulberry32), so every spanning screen shuffles the same way.
function rng(seed) {
    var a = seed >>> 0;
    return function () {
        a = (a + 0x6D2B79F5) >>> 0;
        var t = a;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}

// 0..n-1, in name order, or shuffled by `seed` (Fisher-Yates). A seed of null: Math.random.
function order(n, shuffle, seed) {
    var out = [];
    for (var i = 0; i < n; i++)
        out.push(i);
    if (!shuffle)
        return out;
    var rand = seed === null || seed === undefined ? Math.random : rng(seed);
    for (var j = n - 1; j > 0; j--) {
        var k = Math.floor(rand() * (j + 1));
        var t = out[j];
        out[j] = out[k];
        out[k] = t;
    }
    return out;
}

// Milliseconds to the next whole minute (at least 1).
function msToMinute(nowMs) {
    return Math.max(1, 60000 - (nowMs % 60000));
}
