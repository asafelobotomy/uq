.pragma library
// Low-battery warnings (services/BatteryWatch.qml): when to warn, and what the warning says.
// Pure, so tests/qml/tst_battery.qml covers it.

var LOW = 10;       // percent: "Battery low"
var CRITICAL = 5;   // percent: "Battery almost empty"
var REARM = 3;      // percent above LOW before a warning can come again (gauges jump)

// 0 none, 1 low, 2 critical.
function level(pct) {
    if (!(pct >= 0))
        return 0;
    return pct <= CRITICAL ? 2 : (pct <= LOW ? 1 : 0);
}

// The next state after a reading: `warned` is the level already warned about, `warn` the level
// to warn about now (0: none). Charging clears it; each level warns once per discharge.
function step(warned, pct, discharging) {
    if (!discharging)
        return { warned: 0, warn: 0 };
    var l = level(pct);
    if (l > warned)
        return { warned: l, warn: l };
    if (l === 0 && pct > LOW + REARM)
        return { warned: 0, warn: 0 };
    return { warned: warned, warn: 0 };
}

// "about 25 minutes", "about 1 hour 10 minutes"; "" when unknown.
function timeLeft(secs) {
    if (!(secs > 0))
        return "";
    var m = Math.max(1, Math.round(secs / 60));
    if (m < 60)
        return "about " + m + (m === 1 ? " minute" : " minutes");
    var h = Math.floor(m / 60), r = m % 60;
    return "about " + h + (h === 1 ? " hour" : " hours") + (r > 0 ? " " + r + (r === 1 ? " minute" : " minutes") : "");
}

// The notification for a level: {title, body, urgency, sound}.
function warning(lvl, pct, secs) {
    var left = timeLeft(secs);
    var body = Math.round(pct) + "% left" + (left !== "" ? ", " + left : "") + ". Plug in your charger.";
    if (lvl >= 2)
        return { title: "Battery almost empty", body: body + " The computer will sleep soon if it isn't.",
                 urgency: "critical", sound: "battery-caution" };
    return { title: "Battery low", body: body, urgency: "normal", sound: "battery-low" };
}
