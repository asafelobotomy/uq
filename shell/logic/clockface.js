.pragma library

// Pure helpers for the clock island's styles (shell.bar.options.clock.style): which style is
// meant, the figures a flip or binary clock shows, a clock face's hand angles, and the time in
// words. Dates are JS Dates in local time.

// Every style, in the order the island's settings list them. `ticks` is true for a style that
// moves every second even without "Show seconds".
var STYLES = [
    { id: "digital", name: "Digital", detail: "14:30", ticks: false },
    { id: "blink", name: "Digital, blinking colon", detail: "14:30", ticks: true },
    { id: "flip", name: "Flip clock", detail: "Cards that flip over", ticks: false },
    { id: "analog", name: "Clock face", detail: "Hands on a dial", ticks: false },
    { id: "words", name: "In words", detail: "Half past two", ticks: false },
    { id: "binary", name: "Binary", detail: "Dots for 8, 4, 2 and 1", ticks: false }
];

// The style `opts` (shell.bar.options.clock) asks for; "digital" for none or an unknown one.
function style(opts) {
    var id = opts ? opts.style : undefined;
    for (var i = 0; i < STYLES.length; i++)
        if (STYLES[i].id === id)
            return id;
    return "digital";
}

function styleName(id) {
    for (var i = 0; i < STYLES.length; i++)
        if (STYLES[i].id === id)
            return STYLES[i].name;
    return STYLES[0].name;
}

// Whether the island must wake every second: the seconds are shown, or the colon blinks (which
// it doesn't under reduced motion).
function ticks(id, seconds, reduceMotion) {
    if (id === "words")
        return false;
    return seconds === true || (id === "blink" && !reduceMotion);
}

function _two(n) {
    return n < 10 ? "0" + n : String(n);
}

// The time as text parts: the hour ("14", or "2" on the 12-hour clock), the minute, the second
// ("" unless `seconds`) and "AM"/"PM" ("" on the 24-hour clock).
function parts(date, h24, seconds) {
    var h = date.getHours();
    var hour = h24 ? _two(h) : String(h % 12 === 0 ? 12 : h % 12);
    return {
        hour: hour,
        minute: _two(date.getMinutes()),
        second: seconds ? _two(date.getSeconds()) : "",
        suffix: h24 ? "" : (h < 12 ? "AM" : "PM")
    };
}

// The figure groups of a flip or binary clock: ["14", "30"] or ["2", "30", "45"].
function groups(date, h24, seconds) {
    var p = parts(date, h24, seconds);
    var out = [p.hour, p.minute];
    if (p.second !== "")
        out.push(p.second);
    return out;
}

// The colon of a blinking clock shows on even seconds.
function colonOn(date) {
    return date.getSeconds() % 2 === 0;
}

// Degrees clockwise from 12 for each hand. The hour hand creeps with the minutes; the minute
// hand creeps with the seconds only when they are shown (`seconds`), else it steps once a minute.
function hands(date, seconds) {
    var h = date.getHours() % 12, m = date.getMinutes(), s = seconds ? date.getSeconds() : 0;
    return { hour: h * 30 + m / 2, minute: m * 6 + s / 10, second: s * 6 };
}

// How many dots a binary column needs for a figure that never passes `max` (2 for the tens of
// the hours, 3 for the tens of minutes and seconds, else 4).
function bitCount(max) {
    return max < 2 ? 1 : (max < 4 ? 2 : (max < 8 ? 3 : 4));
}

// The dots of one figure, top (the largest) to bottom (1): bits("5", 4) is
// [false, true, false, true].
function bits(digit, count) {
    var n = Number(digit) || 0;
    var out = [];
    for (var i = count - 1; i >= 0; i--)
        out.push((n & (1 << i)) !== 0);
    return out;
}

// A binary clock's columns for `groups`: [{ group: 0, bits: [...] }, ...]. `group` is the index
// of the pair the column belongs to, so pairs can sit apart.
function columns(groupList, h24) {
    var out = [];
    for (var g = 0; g < groupList.length; g++) {
        var text = groupList[g].length < 2 ? "0" + groupList[g] : groupList[g];
        var tens = g === 0 ? (h24 ? 2 : 1) : 5;
        out.push({ group: g, bits: bits(text.charAt(0), bitCount(tens)) });
        out.push({ group: g, bits: bits(text.charAt(1), 4) });
    }
    return out;
}

var _HOURS = ["twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
              "ten", "eleven"];
var _STEPS = ["", "five past", "ten past", "quarter past", "twenty past", "twenty-five past",
              "half past", "twenty-five to", "twenty to", "quarter to", "ten to", "five to"];

// The time in words to the nearest five minutes: "Two o'clock", "Half past two", "Quarter to
// three", "Noon", "Midnight".
function words(date) {
    var total = date.getHours() * 60 + date.getMinutes() + date.getSeconds() / 60;
    var step = Math.round(total / 5) % 288;
    var hour = Math.floor(step / 12), part = step % 12;
    if (part > 6)
        hour = (hour + 1) % 24;
    var text;
    if (part === 0)
        text = hour === 0 ? "midnight" : (hour === 12 ? "noon" : _HOURS[hour % 12] + " o'clock");
    else
        text = _STEPS[part] + " " + _HOURS[hour % 12];
    return text.charAt(0).toUpperCase() + text.substring(1);
}
