.pragma library

// The events of the subscribed calendars, in the clock's popup: { title, place?, from, to, start,
// end, all_day, calendar } from the bridge's Calendar event, `from` and `to` the first and last
// day as "2026-12-24", `start` and `end` Unix seconds. Pure functions.

function two(n) {
    return (n < 10 ? "0" : "") + n;
}

// A date's key, in its own year, month and day.
function key(date) {
    return date.getFullYear() + "-" + two(date.getMonth() + 1) + "-" + two(date.getDate());
}

// "2026-12-24" as a date.
function day(key) {
    var p = String(key).split("-").map(Number);
    return new Date(p[0], p[1] - 1, p[2]);
}

function events(data) {
    var all = data && Array.isArray(data.events) ? data.events : [];
    return all.filter(function (e) {
        return e && typeof e.title === "string" && typeof e.from === "string" && typeof e.to === "string";
    });
}

// What is on `key`: all-day events first, then by when they start.
function on(all, key) {
    return all.filter(function (e) { return e.from <= key && key <= e.to; })
        .sort(function (a, b) { return (b.all_day === true) - (a.all_day === true) || a.start - b.start; });
}

// Every day between `first` and `last` (keys) with something on it, as { key: true }.
function busy(all, first, last) {
    var out = {};
    all.forEach(function (e) {
        var d = day(e.from > first ? e.from : first);
        var end = e.to < last ? e.to : last;
        for (var k = key(d); k <= end; k = key(d)) {
            out[k] = true;
            d.setDate(d.getDate() + 1);
        }
    });
    return out;
}

// "All day", "09:00 to 09:30", "from 22:00" and "until 02:00" for one that runs over midnight.
function when(e, key, format) {
    if (e.all_day === true || (e.from < key && key < e.to))
        return "All day";
    var at = function (secs) { return Qt.formatDateTime(new Date(secs * 1000), format); };
    if (e.from < key)
        return "until " + at(e.end);
    if (e.to > key)
        return "from " + at(e.start);
    return e.end > e.start ? at(e.start) + " to " + at(e.end) : at(e.start);
}

// The line about calendars that couldn't be read, "" when all is well.
function note(data) {
    var all = data && Array.isArray(data.calendars) ? data.calendars : [];
    var bad = all.filter(function (c) { return c && c.ok === false; });
    if (bad.length === 0)
        return "";
    var names = bad.map(function (c) { return c.name; }).filter(Boolean);
    if (names.length < bad.length)
        names = [bad.length === 1 ? "the calendar" : bad.length + " of the calendars"];
    return "Couldn't read " + names.join(", ") + " just now";
}
