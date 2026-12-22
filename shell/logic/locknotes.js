.pragma library

// The notification counts the lock screen may show (`lockscreen.notifications`): app names and
// numbers, never what a notification says. The shell counts while the screen is locked and keeps
// the result in a file only this user can read; uq-lock, a program of its own, reads it.

var MAX_APPS = 6;
var MAX_NAME = 40;

function path(runtimeDir) {
    return (runtimeDir || "/tmp") + "/uq-lock-notes.json";
}

// `counts` ([{app, n}], newest app first) with one more from `appName`.
function counted(counts, appName) {
    var name = String(appName || "").replace(/[\u0000-\u001f\u007f]/g, " ").trim().slice(0, MAX_NAME) || "Other";
    var list = Array.isArray(counts) ? counts : [];
    var was = list.filter(function (c) { return c.app === name; })[0];
    return [{ app: name, n: (was ? was.n : 0) + 1 }]
        .concat(list.filter(function (c) { return c.app !== name; }));
}

// The file's text as [{app, n}]; [] for anything else. At most MAX_APPS.
function read(text) {
    var v;
    try {
        v = JSON.parse(text);
    } catch (e) {
        return [];
    }
    if (!Array.isArray(v))
        return [];
    return v.filter(function (c) { return c && typeof c.app === "string" && Number(c.n) > 0; })
        .slice(0, MAX_APPS)
        .map(function (c) { return { app: c.app.slice(0, MAX_NAME), n: Math.min(999, Math.floor(Number(c.n))) }; });
}
