.pragma library

// The night light as quick settings shows it (Settings.values.night; uq-core's NightLight).
// Pure, so tests/qml/tst_night.qml covers it.

var WARMEST = 1000, COOLEST = 6000, STEP = 250;

// The saved values with uq-core's defaults for anything missing or of the wrong kind.
function values(night) {
    var n = (night && typeof night === "object") ? night : {};
    var t = (typeof n.temperature === "number" && isFinite(n.temperature)) ? n.temperature : 4000;
    return {
        enabled: n.enabled === true,
        temperature: Math.max(WARMEST, Math.min(COOLEST, Math.round(t))),
        schedule: (n.schedule === "always" || n.schedule === "custom") ? n.schedule : "sun",
        from: typeof n.from === "string" ? n.from : "20:00",
        to: typeof n.to === "string" ? n.to : "06:00"
    };
}

// Slider position for a temperature: 0 is the coolest (least warm), 1 the warmest.
function warmth(kelvin) {
    return (COOLEST - Math.max(WARMEST, Math.min(COOLEST, kelvin))) / (COOLEST - WARMEST);
}

// The temperature for a slider position, to the nearest 100 K.
function kelvin(fraction) {
    var f = Math.max(0, Math.min(1, fraction));
    return Math.round((COOLEST - f * (COOLEST - WARMEST)) / 100) * 100;
}

// One step warmer (dir > 0) or cooler.
function stepped(kelvinNow, dir) {
    return Math.max(WARMEST, Math.min(COOLEST, kelvinNow - (dir > 0 ? STEP : -STEP)));
}

// When it is on, in words. hasPlace: a weather location is set (sunset needs one).
function hours(n, hasPlace) {
    if (n.schedule === "always")
        return "On all day";
    if (n.schedule === "sun" && hasPlace)
        return "Sunset to sunrise";
    return n.from + " to " + n.to;
}
