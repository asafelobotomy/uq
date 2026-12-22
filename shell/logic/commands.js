.pragma library

// look=see>do_'s Commands group: things to do, not find. Built here from a fixed list (and the
// profiles uqd reports), so no provider text is ever run. `kind` is how Enter acts on a row:
// "power" calls Power with the action, "profile" calls ApplyProfile / ProfileOff, and "do:" is a
// switch or a tool of the shell's own (lookseedo/Switches.qml). Rows that end the session or the
// power (`noTop`) never become the top hit, so a half-typed word can't log you out on Enter.

var POWER = [
    { id: "power:lock", action: "lock", title: "Lock screen", icon: "system-lock-screen",
      words: ["lock", "screen", "lock screen"], noTop: false },
    { id: "power:suspend", action: "suspend", title: "Suspend", icon: "system-suspend",
      words: ["suspend", "sleep"], noTop: true },
    { id: "power:logout", action: "logout", title: "Log out", icon: "system-log-out",
      words: ["log out", "logout", "sign out", "exit"], noTop: true },
    { id: "power:reboot", action: "reboot", title: "Restart", icon: "system-reboot",
      words: ["restart", "reboot"], noTop: true },
    { id: "power:poweroff", action: "poweroff", title: "Power off", icon: "system-shutdown",
      words: ["power off", "poweroff", "shut down", "shutdown"], noTop: true }
];

// Switches and tools. `on` is the state (from Switches.state()) that says which of the two titles
// shows; `needs` a state without which the row isn't offered.
var SWITCHES = [
    { id: "do:dark", on: "dark", titles: ["Turn on dark mode", "Turn on light mode"],
      icon: "weather-clear-night", words: ["dark mode", "light mode", "dark theme", "light theme"] },
    { id: "do:dnd", on: "dnd", titles: ["Turn on Do not disturb", "Turn off Do not disturb"],
      icon: "notifications-disabled", words: ["do not disturb", "dnd", "quiet", "silence notifications", "mute notifications"] },
    { id: "do:night", on: "night", titles: ["Turn on the night light", "Turn off the night light"],
      icon: "redshift-status-on", words: ["night light", "blue light", "warm colours", "warm colors"] },
    { id: "do:voice", on: "voice", needs: "voiceReady", titles: ["Turn on Clear voice", "Turn off Clear voice"],
      icon: "audio-input-microphone", words: ["clear voice", "noise removal", "noise suppression", "background noise"] },
    { id: "do:wallpaper", needs: "slideshow", titles: ["Next wallpaper"],
      icon: "preferences-desktop-wallpaper", words: ["next wallpaper", "wallpaper", "change wallpaper"] },
    { id: "do:record", on: "recording", titles: ["Record the screen", "Stop recording"],
      icon: "media-record", words: ["record", "screen record", "recording", "stop recording"] },
    { id: "do:shot", titles: ["Take a screenshot"], icon: "applets-screenshooter",
      words: ["screenshot", "screen shot", "take a screenshot", "capture screen"] },
    { id: "do:shot3", titles: ["Take a screenshot in 3 seconds"], icon: "applets-screenshooter",
      words: ["screenshot in", "screenshot delay", "delayed screenshot", "screenshot timer"] },
    { id: "do:shot10", titles: ["Take a screenshot in 10 seconds"], icon: "applets-screenshooter",
      words: ["screenshot in", "screenshot delay", "delayed screenshot", "screenshot timer"] },
    { id: "do:color", titles: ["Pick a colour from the screen"], icon: "color-picker",
      words: ["colour picker", "color picker", "pick a colour", "pick a color", "eyedropper", "hex colour", "hex color"] },
    { id: "do:read", titles: ["Copy text from the screen"], icon: "edit-copy",
      words: ["copy text", "text from the screen", "read text", "ocr", "qr code", "scan"] },
    { id: "do:overview", titles: ["Show every workspace"], icon: "view-grid",
      words: ["overview", "all workspaces", "every workspace"] },
    { id: "do:keys", titles: ["Keyboard shortcuts"], icon: "input-keyboard",
      words: ["keyboard shortcuts", "shortcuts", "hotkeys"] },
    { id: "do:desktop", titles: ["Show the desktop"], icon: "user-desktop",
      words: ["show desktop", "show the desktop", "desktop"] },
    { id: "do:clipboard", titles: ["Clipboard history"], icon: "edit-paste",
      words: ["clipboard", "paste history"] }
];

// `turn on dark mode` and `dark mode` find the same switch.
function _plain(q) {
    return q.replace(/^(turn|switch) (on|off) (the )?|^(start|stop|open|show|toggle) (the )?/, "");
}

function _hit(q, words) {
    // The query is the start of the command's name or of one of its words.
    for (var i = 0; i < words.length; i++)
        if (words[i].indexOf(q) === 0)
            return true;
    return false;
}

// query: the search text; profiles: profileList() rows; state: Switches.state(), {} when it isn't
// known. At least 3 characters, so one or two
// letters never offer a command. Rows: {id, title, subtitle, icon, score, noTop}.
function search(query, profiles, state, limit) {
    var q = String(query === undefined || query === null ? "" : query).trim().toLowerCase();
    if (q.length < 3)
        return [];
    var out = [];
    for (var i = 0; i < POWER.length; i++) {
        var c = POWER[i];
        if (_hit(q, c.words))
            out.push({ id: c.id, title: c.title, subtitle: "Command", icon: c.icon,
                       score: 0.8, noTop: c.noTop });
    }
    var st = state || {};
    var plain = _plain(q);
    for (var k = 0; k < SWITCHES.length; k++) {
        var w = SWITCHES[k];
        if ((w.needs !== undefined && st[w.needs] !== true)
                || !(_hit(q, w.words) || (plain.length >= 3 && _hit(plain, w.words))))
            continue;
        out.push({ id: w.id, title: w.titles[w.on !== undefined && st[w.on] === true ? 1 : 0],
                   subtitle: "Command", icon: w.icon, score: 0.75, noTop: false });
    }
    var ps = Array.isArray(profiles) ? profiles : [];
    for (var j = 0; j < ps.length; j++) {
        var p = ps[j];
        var name = String(p.name || "");
        var words = ["profile", "switch to " + name.toLowerCase(), name.toLowerCase(),
                     "profile " + name.toLowerCase()];
        if (p.active === true || !_hit(q, words))
            continue;
        out.push({ id: "profile:" + p.id, title: "Switch to profile " + name,
                   subtitle: "Command", icon: "preferences-system", score: 0.7, noTop: false });
    }
    if (ps.some(function (p) { return p.active === true; })
            && _hit(q, ["profile off", "back to normal", "profile"]))
        out.push({ id: "profile-off", title: "Back to normal (profile off)",
                   subtitle: "Command", icon: "preferences-system", score: 0.7, noTop: false });
    out.sort(function (a, b) { return b.score - a.score; });
    return out.slice(0, limit === undefined ? 5 : limit);
}

// App sets in look=see>do_ (uqd's AppSets): opening one by its name, and `save set work` for the
// apps that are open now. sets: [{name, apps: [{name}]}].
function setRows(query, sets) {
    var q = String(query === undefined || query === null ? "" : query).trim();
    var low = q.toLowerCase();
    if (low.length < 3)
        return [];
    var out = [];
    var save = q.match(/^(?:save|keep)\s+(?:.*?\b)?(?:set|apps)\s+(?:as\s+|called\s+)*(.+)$/i);
    if (save) {
        var as = save[1].slice(0, 40);
        out.push({ id: "set-save:" + as, title: "Save the open apps as " + as,
                   subtitle: "App set", icon: "document-save", score: 0.75, noTop: false });
    }
    (Array.isArray(sets) ? sets : []).forEach(function (s) {
        var name = String(s.name || ""), n = name.toLowerCase();
        if (!_hit(low, [n, "open " + n, "app set " + n, "set " + n, "app sets"]))
            return;
        var apps = (s.apps || []).map(function (a) { return String(a.name); });
        out.push({ id: "set:" + name, title: "Open the set " + name,
                   subtitle: apps.slice(0, 4).join(", ") + (apps.length > 4 ? " and " + (apps.length - 4) + " more" : ""),
                   icon: "view-list-icons", score: 0.72, noTop: false });
    });
    return out;
}

// The bridge call for a Commands row id: {call, args}; {run} for a switch of the shell's own; or null.
function activation(id) {
    var s = String(id);
    for (var i = 0; i < POWER.length; i++)
        if (POWER[i].id === s)
            return { call: "Power", args: [POWER[i].action] };
    if (s === "profile-off")
        return { call: "ProfileOff", args: [] };
    if (s.indexOf("profile:") === 0 && s.length > 8)
        return { call: "ApplyProfile", args: [s.slice(8)] };
    if (s.indexOf("set:") === 0 && s.length > 4)
        return { call: "AppSets", args: ["open", s.slice(4)] };
    if (s.indexOf("set-save:") === 0 && s.length > 9)
        return { call: "AppSets", args: ["save", s.slice(9)] };
    for (var k = 0; k < SWITCHES.length; k++)
        if (SWITCHES[k].id === s)
            return { run: s.slice(3) };
    return null;
}
