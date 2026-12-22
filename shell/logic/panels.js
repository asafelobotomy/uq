.pragma library

.import "launcher.js" as L

// The panels look=see>do_ shows for what was typed, beside the plain result rows: which panel a
// group gets, the emoji grid's arrow keys, a typed path's breadcrumbs and the hint line. Pure
// data in, data out.

// "calc" | "emoji" | "path" | "web" | "convert" | "clipboard" (the last two are plain rows with a
// hint of their own) | "" (plain rows) for a group of `query`'s results.
function kind(provider, query) {
    var p = String(provider || "");
    if (p === "calc")
        return "calc";
    if (p === "files:path")
        return "path";
    if (p === "web")
        return "web";
    if (p === "convert" || p === "clipboard")
        return p;
    if (L.classify(query) === "emoji" && p !== "apps")
        return "emoji";
    return "";
}

// How many emoji tiles fit on a line `width` wide, `tile` each.
function columns(width, tile) {
    var t = Math.max(1, Number(tile) || 1);
    return Math.max(1, Math.floor((Number(width) || 0) / t));
}

// "left" | "right" | "up" | "down" for an arrow key's Qt key code, else "".
function arrow(key) {
    switch (key) {
    case Qt.Key_Left: return "left";
    case Qt.Key_Right: return "right";
    case Qt.Key_Up: return "up";
    case Qt.Key_Down: return "down";
    default: return "";
    }
}

// Arrow keys in the emoji grid: "left"/"right" step one, "up"/"down" one line of `cols`.
// Leaving a group's end goes on to the next group (or back to the last).
function moveGrid(selection, groups, key, cols) {
    var gs = groups || [];
    var s = L.clampSelection(selection, gs);
    if (s.group < 0)
        return s;
    var n = gs[s.group].items.length;
    var c = Math.max(1, Number(cols) || 1);
    var step = key === "left" ? -1 : key === "right" ? 1 : key === "up" ? -c : key === "down" ? c : 0;
    var i = s.index + step;
    if (i >= 0 && i < n)
        return { group: s.group, index: i };
    if (key === "up" || key === "left")
        return s.group > 0 ? { group: s.group - 1, index: gs[s.group - 1].items.length - 1 } : s;
    return s.group + 1 < gs.length ? { group: s.group + 1, index: 0 } : { group: s.group, index: n - 1 };
}

// A typed path as clickable steps: `~/Documents/Taxes` → ~, Documents, Taxes, each with the
// text that goes back to it (`~/`, `~/Documents/`, …). [] for anything that isn't a path.
function crumbs(text) {
    var t = String(text === undefined || text === null ? "" : text).trim();
    var head;
    if (t.indexOf("file://") === 0)
        t = t.slice(7);
    if (t.charAt(0) === "~") {
        head = { label: "~", path: "~/" };
        t = t.slice(1);
    } else if (t.indexOf("$HOME") === 0) {
        head = { label: "$HOME", path: "$HOME/" };
        t = t.slice(5);
    } else if (t.charAt(0) === "/") {
        head = { label: "/", path: "/" };
    } else {
        return [];
    }
    var out = [head];
    var parts = t.split("/").filter(function (p) { return p !== ""; });
    var at = head.path;
    for (var i = 0; i < parts.length; i++) {
        at = at + parts[i] + "/";
        out.push({ label: parts[i], path: at });
    }
    return out;
}

// The hint line under the results for the group chosen. `kindNow` is the chosen group's panel
// kind (kind()), `item` its row.
function hint(kindNow, item) {
    switch (kindNow) {
    case "calc":
        return "Enter copies the answer   = carries on from it   Esc closes";
    case "emoji": {
        // The name only: the emoji itself shows in colour in its tile (this line is uQ's font).
        var what = item && item.subtitle ? String(item.subtitle) + "   " : "";
        return what + "Arrows move   Enter copies   Shift+Enter types it";
    }
    case "path":
        return "Tab completes the path   Enter opens it   Shift+Enter shows it in its folder";
    case "web":
        return "Enter opens it in your browser";
    case "convert":
        return item && Array.isArray(item.actions) && item.actions[0] === "copy" ? "Enter copies the answer" : "";
    case "clipboard":
        return "Enter copies it again";
    default:
        return "";
    }
}

// The pill's icon says what look=see>do_ is doing with what was typed: the calculator, a
// terminal, emoji, a folder or the browser; the magnifying glass for a plain search. `lead` is
// the provider of the first group shown.
function pillIcon(query, lead) {
    switch (L.classify(query)) {
    case "run": return "utilities-terminal";
    case "emoji": return "face-smile";
    default: break;
    }
    switch (kind(lead, query)) {
    case "calc":
    case "convert": return "accessories-calculator";
    case "path": return "folder";
    case "web": return "web-browser";
    default: return "system-search";
    }
}
