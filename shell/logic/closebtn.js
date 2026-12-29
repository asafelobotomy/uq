.pragma library
.import "worksort.js" as Sort

// uQ's close button for floating windows whose app draws none (shell/windows/WindowButtons.qml,
// shell.close_buttons). Hyprland draws no title bars, so a window has a close button only if its
// app draws one: GTK apps (their header bar), Firefox and Chromium/Electron apps do; Qt and KDE
// apps, terminals, X11 apps and most games don't. Which kind a program is comes from the libraries
// it has loaded (`/proc/<pid>/maps`) and its program file, read once per process.
// Pure, so tests/qml/tst_closebtn.qml covers it without Hyprland.

// Apps that draw their own close button although their libraries don't say so.
var OWN_CLASSES = ["org.telegram.desktop", "telegramdesktop", "steam", "discord", "vesktop",
    "spotify", "zoom", "obs", "com.obsproject.studio"];
// What, in a process's libraries, means it draws its own window frame.
// Chromium and Electron programs (their frame is drawn by Chromium itself).
var OWN_EXES = /(^|\/)(electron\d*|chrome|chromium|brave|vivaldi(-bin)?|opera|msedge|code(-oss)?|codium|signal-desktop|slack|obsidian|element-desktop|thorium)$/;
// The smallest window that gets a button (px): tooltips and menus some X11 apps open as windows
// are smaller.
var MIN_W = 120;
var MIN_H = 60;
// The button's size and how far it is kept from the window's corner (px).
var SIZE = 26;
var INSET = 6;

// Whether a process needs no close button from uQ (it draws its own, or can't be closed), from its
// libraries (`maps`, the text of /proc/<pid>/maps or the lines that matter) and its program file
// (`exe`).
function ownButton(maps, exe, cls) {
    if (Sort.isHyprDialog(cls))
        return true;
    if (OWN_CLASSES.indexOf(String(cls || "").toLowerCase()) >= 0)
        return true;
    var m = String(maps || "");
    if (/libgtk-[34]\.so|libadwaita-1\.so|libxul\.so|libcef\.so|libelectron/.test(m))
        return true;
    return OWN_EXES.test(String(exe || ""));
}

// A window, from a toplevel's lastIpcObject; null without an address or geometry.
function fromIpc(o) {
    if (!o || typeof o !== "object" || !_pair(o.at) || !_pair(o.size))
        return null;
    var addr = Sort.normAddr(o.address);
    if (addr === null)
        return null;
    return {
        address: addr,
        cls: typeof o["class"] === "string" ? o["class"] : "",
        pid: typeof o.pid === "number" ? o.pid : -1,
        ws: o.workspace && typeof o.workspace.id === "number" ? o.workspace.id : 0,
        x: Number(o.at[0]) || 0,
        y: Number(o.at[1]) || 0,
        w: Number(o.size[0]) || 0,
        h: Number(o.size[1]) || 0,
        floating: o.floating === true,
        hidden: o.hidden === true,
        mapped: o.mapped !== false,
        fullscreen: typeof o.fullscreen === "number" ? o.fullscreen : 0,
        history: typeof o.focusHistoryID === "number" ? o.focusHistoryID : 1e9
    };
}

function _pair(v) {
    return !!v && typeof v === "object" && v.length >= 2;
}

function _overlap(a, b) {
    return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

// The buttons on one screen: `wins` every window, `shown` the workspace ids shown there (its
// workspace and an open special one), `screen` its rectangle {x, y, w, h} in layout coordinates
// and `top` the space reserved at its top (the bar), `own` pid -> true/false (unknown pids get
// none until known). A button sits inside the window's top-right corner; it is left out where a
// window used more recently (so above it) covers that corner, and while a fullscreen window fills
// the workspace. Returns [{ address, x, y, size }] in screen coordinates.
function buttons(wins, shown, screen, own) {
    var out = [], on = [];
    for (var i = 0; i < wins.length; i++) {
        var w = wins[i];
        if (w && shown.indexOf(w.ws) >= 0 && w.mapped && !w.hidden)
            on.push(w);
    }
    for (var f = 0; f < on.length; f++)
        if (on[f].fullscreen > 0)
            return [];
    for (var j = 0; j < on.length; j++) {
        var c = on[j];
        if (!c.floating || c.w < MIN_W || c.h < MIN_H || own[c.pid] !== false)
            continue;
        var b = { x: c.x + c.w - INSET - SIZE, y: c.y + INSET, w: SIZE, h: SIZE };
        var covered = false;
        for (var k = 0; k < on.length && !covered; k++) {
            var o = on[k];
            covered = o !== c && o.floating && o.history < c.history && _overlap(o, b);
        }
        if (covered)
            continue;
        out.push({ address: c.address, x: b.x - screen.x, y: b.y - screen.y, size: SIZE });
    }
    return out;
}

// Where the "Esc again to close" hint goes on screen: in the middle of the window.
function hintAt(w, screen, hintW, hintH) {
    if (!w)
        return null;
    return { x: Math.round(w.x + (w.w - hintW) / 2 - screen.x),
             y: Math.round(w.y + (w.h - hintH) / 2 - screen.y) };
}
