.pragma library

// Pure helpers over Settings.values.shell. An older uqd may send no `shell` at all, so
// undefined, null and missing keys all mean the defaults (every island on, 24-hour clock, UK
// dates, Celsius, built-in provider order).

function islandOn(shell, id) {
    if (!shell || !shell.islands)
        return true;
    return shell.islands[id] !== false;
}

// shell.clock_24h: the 24-hour clock unless set to false (12-hour, with AM and PM).
function clock24(shell) {
    return !(shell && shell.clock_24h === false);
}

function clockFormat(shell) {
    return clock24(shell) ? "HH:mm" : "h:mm AP";
}

// A Qt pattern for a bare hour (the weather's hourly forecast): "14" or "2 PM".
function hourFormat(shell) {
    return clock24(shell) ? "HH" : "h AP";
}

// What a click on the clock's "24-hour clock" row sends: the SetSetting arguments that turn the
// 24-hour clock on or off (uqd's shell.clock_24h, the same value Settings › Date and time writes).
function clock24Args(on) {
    return ["shell.clock_24h", on === true];
}

// shell.date_format: "us" (month first, weeks from Sunday) or "uk" (the default, and what any
// other value means: day first, weeks from Monday).
function dateFormat(shell) {
    return shell && shell.date_format === "us" ? "us" : "uk";
}

// Qt date patterns for `dateFormat`: short (the bar), long (the bar at Large), full (the
// calendar's heading), and the locale the calendar takes its first weekday from.
function datePatterns(shell) {
    if (dateFormat(shell) === "us")
        return { short: "ddd, MMM d", long: "dddd, MMMM d", full: "dddd, MMMM d, yyyy", locale: "en_US" };
    return { short: "ddd d MMM", long: "dddd d MMMM", full: "dddd d MMMM yyyy", locale: "en_GB" };
}

// shell.temp_unit: "f" (Fahrenheit) or "c" (the default, and what any other value means).
function tempUnit(shell) {
    return shell && shell.temp_unit === "f" ? "f" : "c";
}

// Whether a built-in provider is on (it is unless the saved preferences list it as off).
function providerEnabled(shell, id) {
    var list = shell && Array.isArray(shell.providers) ? shell.providers : [];
    for (var i = 0; i < list.length; i++)
        if (list[i] && list[i].id === id)
            return list[i].enabled !== false;
    return true;
}

function providerOrder(shell) {
    var out = [];
    var list = shell && Array.isArray(shell.providers) ? shell.providers : [];
    for (var i = 0; i < list.length; i++) {
        var p = list[i];
        if (p && typeof p.id === "string" && p.enabled !== false)
            out.push(p.id);
    }
    return out;
}

// shell.edge_indicators: the screen-edge tabs for the window or workspace beside this one
// (shell/edge/). On unless set to false.
function edgeIndicators(shell) {
    return !(shell && shell.edge_indicators === false);
}

// shell.edge_titles: those tabs also show the window's title. Off (icon only) unless true.
function edgeTitles(shell) {
    return !!(shell && shell.edge_titles === true);
}

// shell.fit_windows: keep floating windows inside their screen (shell/windows/FitWindows.qml).
// On unless set to false.
function fitWindows(shell) {
    return !(shell && shell.fit_windows === false);
}

// shell.edge_style: "peek" (a slice of the window at the edge) or "tab" (the default, and what
// any other value means).
function edgeStyle(shell) {
    return shell && shell.edge_style === "peek" ? "peek" : "tab";
}

// The value of `key` in [settings.<group>] of uqd's state.toml, as written ("true", "false", a
// quoted word), or "" when it isn't there. For the lock screen: a process of its own, which never
// talks to uqd.
function fromState(text, group, key) {
    if (typeof text !== "string")
        return "";
    var lines = text.split(/\r?\n/), inside = false;
    for (var i = 0; i < lines.length; i++) {
        var head = /^\s*\[([^\]]*)\]\s*(#.*)?$/.exec(lines[i]);
        if (head) {
            inside = head[1].trim() === "settings." + group;
            continue;
        }
        var row = inside ? /^\s*([a-z0-9_]+)\s*=\s*("[^"]*"|[^\s#]+)\s*(#.*)?$/.exec(lines[i]) : null;
        if (row && row[1] === key)
            return row[2];
    }
    return "";
}

// 12-hour only when the file says clock_24h = false. Anything else, a missing or unreadable file
// included, is uQ's 24-hour default.
function clock24FromState(text) {
    return fromState(text, "shell", "clock_24h") !== "false";
}

// What the lock screen may show (settings.lockscreen); all of it off unless turned on.
function lockExtras(text) {
    function on(key) { return fromState(text, "lockscreen", key) === "true"; }
    return { media: on("media"), battery: on("battery"), notifications: on("notifications") };
}

// shell.close_buttons: uQ's close button on floating windows whose app draws none
// (shell/windows/WindowButtons.qml). On unless set to false.
function closeButtons(shell) {
    return !(shell && shell.close_buttons === false);
}

// shell.window_pictures: pictures of the windows in the overview, the switcher and under the
// bar's tabs (core/WindowShot.qml). On unless set to false.
function windowPictures(shell) {
    return !(shell && shell.window_pictures === false);
}
