.pragma library

// The area picker's pure rules (screenshot/AreaPicker.qml owns the windows and the processes).
// The picker is drawn by the shell for `uq-screenshot region` (Print) and for `uq-record`
// (Shift+Print): drag out an area, click a window to take just that window, or press Enter (or
// the Screen button) for the whole screen. Every rectangle here is in Hyprland's layout
// coordinates (logical pixels, the same ones `hyprctl` and `grim -g` use).

// What the picker is for: a screenshot, a recording, or copying the text there (`uqctl read`).
var PURPOSES = ["shot", "record", "read"];

function validPurpose(p) {
    return PURPOSES.indexOf(p) >= 0;
}

// A press that moves less than this is a click (pick the window under it), not a drag.
var DRAG_MIN = 4;

function num(v) {
    var n = Number(v);
    return isFinite(n) ? n : 0;
}

// The windows a person can see now, topmost first, from `hyprctl clients -j` and
// `hyprctl monitors -j`: mapped, not hidden, and on a workspace a monitor is showing (its active
// one, or its open special workspace). A special workspace sits over the normal one, fullscreen
// over tiled, floating over tiled, and the most recently focused first within each.
function visibleWindows(clients, monitors) {
    var shown = {}, special = {};
    var ms = Array.isArray(monitors) ? monitors : [];
    for (var i = 0; i < ms.length; i++) {
        var m = ms[i] || {};
        if (m.activeWorkspace && m.activeWorkspace.id !== undefined)
            shown[m.activeWorkspace.id] = true;
        if (m.specialWorkspace && m.specialWorkspace.id)
            special[m.specialWorkspace.id] = shown[m.specialWorkspace.id] = true;
    }
    var out = [];
    var cs = Array.isArray(clients) ? clients : [];
    for (var j = 0; j < cs.length; j++) {
        var c = cs[j] || {};
        if (c.mapped === false || c.hidden === true || !c.workspace || !shown[c.workspace.id])
            continue;
        if (!Array.isArray(c.at) || !Array.isArray(c.size))
            continue;
        var w = num(c.size[0]), h = num(c.size[1]);
        if (w < 1 || h < 1)
            continue;
        out.push({
            x: num(c.at[0]), y: num(c.at[1]), w: w, h: h,
            title: typeof c.title === "string" ? c.title : "",
            rank: [special[c.workspace.id] ? 1 : 0, c.fullscreen ? 1 : 0, c.floating ? 1 : 0,
                   -num(c.focusHistoryID)]
        });
    }
    out.sort(function (a, b) {
        for (var k = 0; k < a.rank.length; k++)
            if (a.rank[k] !== b.rank[k])
                return b.rank[k] - a.rank[k];
        return 0;
    });
    return out.map(function (o) { return { x: o.x, y: o.y, w: o.w, h: o.h, title: o.title }; });
}

// The topmost window under (x, y), or null.
function windowAt(wins, x, y) {
    for (var i = 0; i < wins.length; i++) {
        var r = wins[i];
        if (x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
            return r;
    }
    return null;
}

// The rectangle between two corners of a drag, whichever way it went.
function rectFrom(x0, y0, x1, y1) {
    return { x: Math.min(x0, x1), y: Math.min(y0, y1), w: Math.abs(x1 - x0), h: Math.abs(y1 - y0) };
}

function isDrag(r) {
    return !!r && r.w >= DRAG_MIN && r.h >= DRAG_MIN;
}

// `r` cut to `bounds` (a window half off the screen is captured only where it is on it), in
// whole pixels. Null when nothing is left.
function clip(r, bounds) {
    if (!r || !bounds)
        return null;
    var x0 = Math.max(r.x, bounds.x), y0 = Math.max(r.y, bounds.y);
    var x1 = Math.min(r.x + r.w, bounds.x + bounds.w), y1 = Math.min(r.y + r.h, bounds.y + bounds.h);
    x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
    if (x1 - x0 < 1 || y1 - y0 < 1)
        return null;
    return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

// "x,y wxh", as grim -g, slurp and uq-record take it.
function geometry(r) {
    return Math.round(r.x) + "," + Math.round(r.y) + " " + Math.round(r.w) + "x" + Math.round(r.h);
}

// The size shown beside the selection: "640 × 480".
function sizeLabel(r) {
    return r ? Math.round(r.w) + " × " + Math.round(r.h) : "";
}

// The hint at the top of the picker.
function hint(purpose) {
    if (purpose === "read")
        return "Drag over the text or QR code to copy it, or click a window. Enter reads the whole screen, Esc cancels.";
    var what = purpose === "record" ? "record" : "capture";
    return "Drag an area or click a window to " + what + " it. Enter takes the whole screen, Esc cancels.";
}

// The command a finished pick runs (each value its own argument, nothing goes through a shell).
// `pick` is {kind: "area"|"window", rect} or {kind: "screen", output}; `sound` adds the computer's
// sound to a recording.
function command(purpose, pick, sound) {
    if (!pick || !validPurpose(purpose))
        return null;
    if (pick.kind === "screen") {
        if (typeof pick.output !== "string" || !/^[A-Za-z0-9._-]+$/.test(pick.output))
            return null;
        if (purpose === "read")
            return ["uqctl", "read", "screen", pick.output];
        return purpose === "shot" ? ["uq-screenshot", "screen", pick.output]
            : ["uq-record", "start"].concat(sound ? ["--audio"] : []).concat(["screen", pick.output]);
    }
    if ((pick.kind !== "area" && pick.kind !== "window") || !pick.rect || pick.rect.w < 1 || pick.rect.h < 1)
        return null;
    var geo = geometry(pick.rect);
    if (purpose === "read")
        return ["uqctl", "read", "area", geo];
    return purpose === "shot" ? ["uq-screenshot", "area", geo]
        : ["uq-record", "start"].concat(sound ? ["--audio"] : []).concat(["area", geo]);
}
