.pragma library

// The screen's corners: which ones do something (the `corners.*` settings), and when they are
// left alone. Pure data in, data out.

var CORNERS = ["top_left", "top_right", "bottom_left", "bottom_right"];
// How long the pointer stays in the corner before it counts: passing through does nothing.
var DWELL_MS = 250;

// [{corner, action}] for the corners that do something, from the settings' `corners` group.
function active(settings) {
    var s = settings && typeof settings === "object" ? settings : {};
    return CORNERS.filter(function (c) { return typeof s[c] === "string" && s[c] !== "" && s[c] !== "none"; })
        .map(function (c) { return { corner: c, action: s[c] }; });
}

// Whether an app fills the screen (real fullscreen, not a maximized window) on workspace `wsId`.
// `clients` are Hyprland's own window records.
function filled(clients, wsId) {
    return (clients || []).some(function (o) {
        return !!o && !!o.workspace && o.workspace.id === wsId && (Number(o.fullscreen) & 2) === 2;
    });
}
