.pragma library

// The window switcher (Alt+Tab, the controller's home button): which windows it lists, in what
// order, and where the highlight goes. Pure functions; shell/input/Switcher.qml reads Hyprland
// and draws them.

// The windows to list, most recently used first, from Hyprland's toplevels as plain objects
// { address, title, cls, ws, wsName, history, minimised }. `history` is Hyprland's
// focusHistoryID (0 is the focused window, then the one before it, and so on; -1 or missing
// when unknown). Special workspaces (the scratchpad, look=see>do_'s terminal) are left out,
// except minimised windows, which come last in the order they were used.
function order(list) {
    var shown = list.filter(function (w) {
        if (!w || !w.address)
            return false;
        if (w.minimised)
            return true;
        return String(w.wsName || "").indexOf("special:") !== 0;
    });
    var rank = function (w) {
        var h = typeof w.history === "number" && w.history >= 0 ? w.history : 100000;
        return (w.minimised ? 1000000 : 0) + h;
    };
    return shown.slice().sort(function (a, b) {
        var d = rank(a) - rank(b);
        return d !== 0 ? d : String(a.address).localeCompare(String(b.address));
    });
}

// Only the windows of `cls`'s app (Alt+`), or all of them for an empty one.
function ofApp(list, cls) {
    return cls ? list.filter(function (w) { return w.cls === cls; }) : list;
}

// Where the highlight starts when the switcher opens: on the window used before this one (so a
// quick Alt+Tab swaps the two), or the last one going backwards. One window: on it.
function start(n, back) {
    if (n <= 0)
        return -1;
    if (n === 1)
        return 0;
    return back ? n - 1 : 1;
}

// One step from `i` among `n`, wrapping: "next", "prev", or an arrow ("left", "right", "up",
// "down") on a grid `cols` wide. Up and down stay in the same column when they can.
function step(i, n, how, cols) {
    if (n <= 0)
        return -1;
    var c = Math.max(1, cols || n);
    var at = i < 0 ? 0 : i;
    switch (how) {
    case "next":
    case "right":
        return (at + 1) % n;
    case "prev":
    case "left":
        return (at - 1 + n) % n;
    case "down":
        return at + c < n ? at + c : at % c;
    case "up":
        if (at - c >= 0)
            return at - c;
        var last = at % c + Math.floor((n - 1 - at % c) / c) * c;
        return last < n ? last : n - 1;
    }
    return at;
}

// What the card under a window says: its title, else its app.
function label(w) {
    var t = String(w.title || "").trim();
    return t !== "" ? t : String(w.cls || "Window");
}

// The line under the title: the workspace, or that the window is minimised.
function where(w) {
    if (w.minimised)
        return "Minimised";
    return w.ws > 0 ? "Workspace " + w.ws : "";
}

// Whether Alt came up just before Alt+Tab reached the shell (the release travels on Hyprland's
// event socket, the shortcut on the global-shortcuts protocol, and the first can overtake the
// second): then the switcher picks as soon as it opens. `altUpAt` 0 means no release waiting.
function altAlreadyUp(now, altUpAt, grace) {
    return altUpAt > 0 && now >= altUpAt && now - altUpAt < grace;
}
