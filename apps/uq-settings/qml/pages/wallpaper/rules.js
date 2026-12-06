.pragma library

// Plain-words helpers for the Wallpaper page's rules (pure, tested in
// tests/settings-qml/tst_wallpaper_rules_page.qml). The saved shape is uqd's
// (crates/uq-core/src/settings/wallpaper/rules.rs); the shell decides which rule matches.

var STATES = [
    { id: "", name: "Any time" },
    { id: "dark", name: "With a dark theme" },
    { id: "light", name: "With a light theme" },
    { id: "battery", name: "On battery" },
    { id: "plugged", name: "Plugged in" },
    { id: "dnd", name: "With Do not disturb on" }
];
var DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
var MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function stateName(id) {
    for (var i = 0; i < STATES.length; i++)
        if (STATES[i].id === id)
            return STATES[i].name;
    return "";
}

// [1..7] as words: "Weekdays", "Weekends", "Every day", or "Mon, Wed".
function daysText(days) {
    var d = (days || []).slice().sort();
    var key = d.join(",");
    if (key === "1,2,3,4,5")
        return "Weekdays";
    if (key === "6,7")
        return "Weekends";
    if (d.length === 7)
        return "Every day";
    return d.map(function (n) { return DAYS[n - 1]; }).join(", ");
}

// "12-25" → "25 Dec".
function dayText(mmdd) {
    var m = /^(\d\d)-(\d\d)$/.exec(String(mmdd));
    return m ? Number(m[2]) + " " + MONTHS[Number(m[1]) - 1] : String(mmdd);
}

// When the rule applies, in words: "Weekdays, 09:00 to 17:00, plugged in".
function whenText(rule) {
    var parts = [];
    if (rule.date_from && rule.date_to)
        parts.push(rule.date_from === rule.date_to ? "On " + dayText(rule.date_from)
            : dayText(rule.date_from) + " to " + dayText(rule.date_to));
    if (rule.days && rule.days.length)
        parts.push(daysText(rule.days));
    if (rule.time_from && rule.time_to)
        parts.push(rule.time_from + " to " + rule.time_to);
    if (rule.state)
        parts.push(stateName(rule.state).toLowerCase());
    var s = parts.join(", ");
    return s ? s.charAt(0).toUpperCase() + s.substring(1) : "";
}

function baseName(path) {
    var p = String(path || "");
    var i = p.lastIndexOf("/");
    return i >= 0 ? p.substring(i + 1) : p;
}

// What the rule shows: "Slideshow: night" or "Picture: lake.jpg".
function showText(rule) {
    return rule.folder ? "Slideshow: " + baseName(rule.folder) : "Picture: " + baseName(rule.image);
}

// The list with item i moved by d (-1 up, 1 down); the same list when it can't move.
function moved(list, i, d) {
    var j = i + d;
    if (i < 0 || i >= list.length || j < 0 || j >= list.length)
        return list;
    var out = list.slice();
    var t = out[i];
    out[i] = out[j];
    out[j] = t;
    return out;
}

// The list without item i, or with it replaced (i = -1 appends).
function without(list, i) {
    return list.filter(function (_, k) { return k !== i; });
}
function withRule(list, i, rule) {
    var out = (list || []).slice();
    if (i >= 0 && i < out.length)
        out[i] = rule;
    else
        out.push(rule);
    return out;
}

// A rule from the dialog's fields: only the conditions that are switched on, and "" fields
// left out. Returns {rule} or {error} in plain words.
function build(f) {
    var r = {};
    if (f.name && f.name.trim() !== "")
        r.name = f.name.trim();
    if (f.useTime) {
        if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(f.timeFrom) || !/^([01]\d|2[0-3]):[0-5]\d$/.test(f.timeTo))
            return { error: "Write the times as hours and minutes, such as 07:30." };
        if (f.timeFrom === f.timeTo)
            return { error: "The start and end times are the same." };
        r.time_from = f.timeFrom;
        r.time_to = f.timeTo;
    }
    if (f.useDates) {
        r.date_from = f.dateFrom;
        r.date_to = f.dateTo;
    }
    if (f.days && f.days.length > 0 && f.days.length < 7)
        r.days = f.days.slice().sort();
    if (f.state)
        r.state = f.state;
    if (!r.time_from && !r.date_from && !r.days && !r.state)
        return { error: "Choose when the rule applies: a time, dates, days or a state." };
    var path = String(f.path || "").trim();
    if (path === "" || path.charAt(0) !== "/")
        return { error: f.isFolder ? "Choose a folder." : "Choose a picture." };
    if (f.isFolder)
        r.folder = path;
    else
        r.image = path;
    return { rule: r };
}

// "MM-DD" from a month (1-12) and day, the day clamped to the month (29 for February).
function mmdd(month, day) {
    var last = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1];
    var d = Math.min(Math.max(1, day), last);
    return (month < 10 ? "0" : "") + month + "-" + (d < 10 ? "0" : "") + d;
}
