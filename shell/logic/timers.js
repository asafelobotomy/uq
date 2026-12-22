.pragma library

// Timers and alarms as uqd keeps them ({ id, name, at, seconds, paused?, time?, days?, off?,
// ringing? }, times in Unix seconds): what the clock and the ringing card say about them.
// Pure functions; core/Timers.qml holds the list.

// How long the sound of one that rings repeats. The card stays until it is answered.
var RING_MS = 3 * 60 * 1000;
var DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

// What uqd sent, or an empty list for anything else.
function list(data) {
    return Array.isArray(data) ? data.filter(function (e) {
        return e && typeof e.id === "string" && typeof e.at === "number";
    }) : [];
}

function isTimer(e) {
    return !e.time;
}

// Seconds left on a timer; a paused one's stand still.
function left(e, now) {
    var s = typeof e.paused === "number" ? e.paused : e.at - now;
    return Math.max(0, Math.ceil(s));
}

// "4:05", or "1:02:09" from an hour up.
function countdown(seconds) {
    var h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60, s = seconds % 60;
    var two = function (n) { return (n < 10 ? "0" : "") + n; };
    return h > 0 ? h + ":" + two(m) + ":" + two(s) : m + ":" + two(s);
}

// "07:30" as the clock is set: "7:30 am" with the 12-hour one.
function clock(time, h24) {
    var p = String(time).split(":");
    var h = Number(p[0]);
    if (h24 || p.length !== 2 || isNaN(h))
        return String(time);
    return (h % 12 === 0 ? 12 : h % 12) + ":" + p[1] + (h < 12 ? " am" : " pm");
}

// "Weekdays", "Mon, Wed", or "" for an alarm that rings once.
function days(list) {
    // A row's own copy (modelData) is a list QML made, which Array.isArray doesn't know.
    var d = list && list.length > 0 ? Array.prototype.slice.call(list) : [];
    var key = d.join("");
    if (key === "")
        return "";
    if (key === "12345")
        return "Weekdays";
    if (key === "67")
        return "Weekends";
    if (key === "1234567")
        return "Every day";
    return d.map(function (n) { return DAYS[n - 1] || ""; }).filter(Boolean).join(", ");
}

// "Tea", "Timer" or "Alarm".
function title(e) {
    return e.name ? e.name : isTimer(e) ? "Timer" : "Alarm";
}

// The line under the title: how long it was set for, or the days.
function detail(e) {
    if (!isTimer(e))
        return e.off ? "Off" : days(e.days) || "Once";
    return typeof e.paused === "number" ? "Paused" : "";
}

// The two in one, for a narrow row: "Tea (paused)", "Bins (mon)"; an alarm without a name is said by
// its days alone, since its time stands beside it.
function line(e) {
    var d = detail(e);
    if (!isTimer(e) && !e.name)
        return d;
    return title(e) + (d !== "" ? " (" + d.toLowerCase() + ")" : "");
}

function ringing(all) {
    return all.filter(function (e) { return e.ringing === true; });
}

// The running timer that ends first, for the clock on the bar; null when none runs.
function soonest(all) {
    return all.filter(function (e) {
        return isTimer(e) && !e.ringing && typeof e.paused !== "number";
    }).reduce(function (a, b) { return a === null || b.at < a.at ? b : a; }, null);
}

// The list in the clock's popup: what rings, timers by when they end, then alarms by time.
function ordered(all) {
    var rank = function (e) { return e.ringing ? 0 : isTimer(e) ? 1 : 2; };
    return all.slice().sort(function (a, b) {
        if (rank(a) !== rank(b))
            return rank(a) - rank(b);
        return isTimer(a) ? a.at - b.at : String(a.time).localeCompare(String(b.time));
    });
}

// What was typed in the popup's field, as uqd reads it: the word "timer" or "alarm" may be left
// out ("10 min tea", "7:30 weekdays"). "" when nothing was typed.
function request(text) {
    var t = String(text || "").trim();
    if (t === "" || /^(timer|alarm|set|wake)\b/i.test(t) || /\btimer\b/i.test(t))
        return t;
    return (/^(at\s+)?\d{1,2}([:.]\d\d|\s?[ap]m\b)/i.test(t) ? "alarm " : "timer ") + t;
}
