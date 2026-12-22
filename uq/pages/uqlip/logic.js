.pragma library

// Pure helpers for the Clipboard page (tested with Node and qmltestrunner).

// The first problem in a command's result, or "" when it worked or was cancelled.
function problemOf(result) {
    if (!result || result.cancelled)
        return "";
    if (result.error)
        return String(result.error);
    return "";
}

// One line about the history from `uqctl clip status --json`.
function describe(status) {
    if (!status)
        return "The clipboard history isn't running.";
    var n = status.count || 0;
    var kept = n === 1 ? "1 item kept" : n + " items kept";
    var pinned = status.pinned > 0 ? ", " + status.pinned + " pinned" : "";
    var state = status.enabled === false ? "Off" : (status.paused ? "Paused" : "Recording");
    return state + ". " + kept + pinned + ".";
}

// The apps list as shown: sorted, no repeats ignoring case.
function apps(config) {
    var seen = {}, out = [];
    ((config && config.privacy && config.privacy.ignore_apps) || []).forEach(function (a) {
        var k = String(a).toLowerCase();
        if (!seen[k]) {
            seen[k] = true;
            out.push(String(a));
        }
    });
    out.sort(function (a, b) { return a.toLowerCase() < b.toLowerCase() ? -1 : 1; });
    return out;
}

// Whether `name` is something the page may pass to the ignore commands (the same rule as page.toml).
function validApp(name) {
    return /^[A-Za-z0-9][A-Za-z0-9._ -]{0,63}$/.test(String(name));
}

// The longest text kept, in KB, as the config stores it (bytes).
function textKb(config) {
    var b = config && config.privacy ? config.privacy.max_text_bytes : 0;
    return Math.max(1, Math.round((b || 1048576) / 1024));
}

// Where the history opens (`popup` in the config), and what the page calls each place.
var PLACES = ["centre", "island"];
var PLACE_LABELS = ["In the centre of the screen", "As a dropdown from the bar island"];

function placeIndex(config) {
    return Math.max(0, PLACES.indexOf(config ? config.popup : ""));
}

// The settings that aren't at their default, {settingId: the default in words}, from the
// `defaults` the config comes with (none from an older uqctl).
function changed(config) {
    var out = {}, d = config && config.defaults;
    if (!d)
        return out;
    function row(id, now, normal, words) {
        if (now !== undefined && normal !== undefined && now !== normal)
            out[id] = words !== undefined ? words : normal === true ? "On" : normal === false ? "Off" : String(normal);
    }
    ["enabled", "expire_hours", "clear_on_login", "max_items", "max_entry_mb"].forEach(function (k) { row(k, config[k], d[k]); });
    row("popup", config.popup, d.popup, PLACE_LABELS[placeIndex(d)]);
    var p = config.privacy || {}, dp = d.privacy || {};
    row("skip_secret_looking", p.skip_secret_looking, dp.skip_secret_looking);
    row("max_text_kb", textKb(config), textKb(d));
    return out;
}

// What `set` takes to put setting `id` back.
function defaultOf(config, id) {
    var d = config.defaults;
    if (id === "skip_secret_looking")
        return d.privacy.skip_secret_looking;
    return id === "max_text_kb" ? textKb(d) : d[id];
}
