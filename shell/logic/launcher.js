.pragma library

.import "commands.js" as Commands

// Launcher logic shared by look=see>do_ and the app menu: query classification, the surface state
// machine, keyboard selection, and what Enter does with a row. Pure data in, data out; nothing
// here runs anything, and provider strings are passed through untouched for UqText to render.

var DEFAULT_ICON = "system-search";

// "calc" | "run" | "emoji" | "search", from the leading `=`, `>` or `:` (after trimming).
function classify(query) {
    var q = String(query === undefined || query === null ? "" : query).trim();
    switch (q.charAt(0)) {
    case "=": return "calc";
    case ">": return "run";
    case ":": return "emoji";
    default: return "search";
    }
}

function nextGeneration(g) {
    return (Number(g) || 0) + 1;
}

// --- surface state machine ---
// state: { open: "closed" | "lookseedo" | "appmenu" | "quicksettings" | "notifcentre" | "powermenu" | "desktopmenu", wipe: bool }. `wipe` is true when the
// transition closed a surface (or locked), so that surface must clear its query and results.

var SURFACES = ["closed", "lookseedo", "appmenu", "quicksettings", "notifcentre", "powermenu", "desktopmenu"];

function initialState() {
    return { open: "closed", wipe: false };
}

function transition(state, event) {
    var open = state && SURFACES.indexOf(state.open) >= 0 ? state.open : "closed";
    var target;
    switch (event) {
    case "toggleLookseedo": target = open === "lookseedo" ? "closed" : "lookseedo"; break;
    case "toggleAppMenu": target = open === "appmenu" ? "closed" : "appmenu"; break;
    case "toggleQuickSettings": target = open === "quicksettings" ? "closed" : "quicksettings"; break;
    case "toggleNotifCentre": target = open === "notifcentre" ? "closed" : "notifcentre"; break;
    case "togglePowerMenu": target = open === "powermenu" ? "closed" : "powermenu"; break;
    case "toggleDesktopMenu": target = open === "desktopmenu" ? "closed" : "desktopmenu"; break;
    case "close": target = "closed"; break;
    case "lock": return { open: "closed", wipe: true };
    default: return { open: open, wipe: false };
    }
    return { open: target, wipe: open !== "closed" && target !== open };
}

// --- selection ---
// sections: [{items: [...]}, ...] (see sections()); selection: {group, index}; {-1, -1} = none.

function _flat(groups) {
    var out = [];
    var gs = groups || [];
    for (var g = 0; g < gs.length; g++) {
        var n = gs[g] && gs[g].items ? gs[g].items.length : 0;
        for (var i = 0; i < n; i++)
            out.push({ group: g, index: i });
    }
    return out;
}

function _none() {
    return { group: -1, index: -1 };
}

function clampSelection(selection, groups) {
    var flat = _flat(groups);
    if (flat.length === 0)
        return _none();
    var s = selection || {};
    var g = Number(s.group), i = Number(s.index);
    if (!(g >= 0 && g < groups.length) || !groups[g].items || groups[g].items.length === 0)
        return flat[0];
    var n = groups[g].items.length;
    return { group: g, index: i >= 0 ? Math.min(i, n - 1) : 0 };
}

function _pos(flat, s) {
    for (var k = 0; k < flat.length; k++)
        if (flat[k].group === s.group && flat[k].index === s.index)
            return k;
    return 0;
}

// key: "up" | "down" (wrap over the whole list) | "tab" | "backtab" (first item of the next or
// previous non-empty group, wrapping).
function move(selection, groups, key) {
    var flat = _flat(groups);
    if (flat.length === 0)
        return _none();
    var g0 = selection ? Number(selection.group) : -1;
    if (!(g0 >= 0 && g0 < groups.length) || !groups[g0].items || groups[g0].items.length === 0)
        return flat[0];   // no valid selection: start at the top instead of moving
    var s = clampSelection(selection, groups);
    var p = _pos(flat, s);
    var n = flat.length;
    switch (key) {
    case "down": return flat[(p + 1) % n];
    case "up": return flat[(p - 1 + n) % n];
    case "tab":
    case "backtab": {
        var heads = [];
        for (var k = 0; k < n; k++)
            if (flat[k].index === 0)
                heads.push(flat[k]);
        var h = 0;
        for (var j = 0; j < heads.length; j++)
            if (heads[j].group === s.group)
                h = j;
        var step = key === "tab" ? 1 : -1;
        return heads[(h + step + heads.length) % heads.length];
    }
    default: return s;
    }
}

// Tab on a typed path: the text to put in the field, or null when no path rows show (Tab then
// moves between the groups). A path row's title is the path as typed (`~/Documents/`). The chosen
// row fills in; when the field already says it, the next row that differs does, so Tab on a
// folder steps into it.
var PATH_PROVIDER = "files:path";

function pathCompletion(groups, selection, text) {
    var rows = [], at = -1;
    var gs = groups || [];
    for (var g = 0; g < gs.length; g++) {
        if (!gs[g] || gs[g].provider !== PATH_PROVIDER || !gs[g].items)
            continue;
        for (var i = 0; i < gs[g].items.length; i++) {
            var t = gs[g].items[i] ? gs[g].items[i].title : null;
            if (typeof t !== "string" || t === "")
                continue;
            if (selection && selection.group === g && selection.index === i)
                at = rows.length;
            rows.push(t);
        }
    }
    if (rows.length === 0)
        return null;
    var cur = String(text === undefined || text === null ? "" : text).trim();
    for (var k = Math.max(at, 0); k < rows.length; k++)
        if (rows[k] !== cur)
            return rows[k];
    return cur;
}

// Turns rank.merge() output into the rows look=see>do_ draws: a top-hit section (top: true), then
// the groups, with the top hit taken out of its own group and empty groups dropped.
function sections(merged) {
    var out = [];
    if (!merged)
        return out;
    var top = merged.topHit;
    if (top && top.item)
        out.push({ provider: top.provider, providerName: top.providerName, top: true,
                   items: [top.item] });
    var gs = merged.groups || [];
    for (var g = 0; g < gs.length; g++) {
        var items = gs[g].items || [];
        if (top && top.item && gs[g].provider === top.provider) {
            items = items.filter(function (it) {
                return it !== top.item && !(it && it.id === top.item.id);
            });
        }
        if (items.length > 0)
            out.push({ provider: gs[g].provider, providerName: gs[g].providerName, top: false,
                       items: items });
    }
    return out;
}

// Whether the shown rows are out of date for what's in the field: a debounced search is still
// pending, or the trimmed text differs from the query the rows came from. Activating a stale row
// would launch the previous query's app or run the previous `>` command.
function resultsStale(searchPending, query, searched) {
    var q = String(query === undefined || query === null ? "" : query).trim();
    var s = String(searched === undefined || searched === null ? "" : searched);
    return searchPending === true || q !== s;
}

// What Enter does with a row: { kind: "launch"|"copy"|"activate", call, args, close }.
// Only bridge calls; provider data is never executed. null when the row can't be activated.
// `alt` is Shift+Enter: the row's second action, where it has one (Run in the background, an
// emoji provider's "type it").
function activation(provider, item, alt) {
    var p = String(provider === undefined || provider === null ? "" : provider);
    if (p === "" || !item || typeof item.id !== "string" || item.id === "")
        return null;
    if (p === "apps")
        return { kind: "launch", call: "Launch", args: [{ desktop_id: item.id }], close: true };
    if (p === "run") {
        // Enter runs it in the default terminal; Shift+Enter in the background.
        var terminal = alt !== true && Array.isArray(item.actions) && item.actions[0] === "terminal";
        return { kind: "launch", call: "Launch",
                 args: [terminal ? { run_id: item.id, terminal: true } : { run_id: item.id }],
                 close: true };
    }
    if (p === "commands") {
        var c = Commands.activation(item.id);
        if (c === null)
            return null;
        if (c.run !== undefined)
            return { kind: "switch", run: c.run, close: true };
        return { kind: "command", call: c.call, args: c.args, close: true };
    }
    if (p === "calc")
        return { kind: "copy", call: "Activate", args: ["calc", item.id, "copy"], close: false };
    // A conversion's answer is copied; the row about exchange rates opens their setting.
    if (p === "convert") {
        var copies = Array.isArray(item.actions) && item.actions[0] === "copy";
        return { kind: copies ? "copy" : "activate", call: "Activate",
                 args: [p, item.id, copies ? "copy" : "open"], close: !copies };
    }
    if (p === "clipboard")
        return { kind: "switch", run: "clip:" + item.id, close: true };
    // An open window: focus it (the pointer stays put), or bring a minimised one back to the
    // workspace on show (`toWs`).
    if (p === "windows") {
        if (item.minimised === true)
            return { kind: "window", call: "Dispatch",
                     args: ["restore", { address: item.id, to_ws: Number(item.toWs) > 0 ? Number(item.toWs) : 1 }],
                     close: true };
        return { kind: "window", call: "Dispatch",
                 args: ["focus_window", { address: item.id, keep_pointer: true }], close: true };
    }
    // A file or folder: Enter opens it, Shift+Enter shows it picked in the folder it is in.
    if (p.indexOf("files:") === 0)
        return { kind: "activate", call: "Activate", args: [p, item.id, alt === true ? "show" : ""], close: true };
    var acts = item.actions;
    var at = alt === true && acts && acts.length > 1 ? 1 : 0;
    var action = acts && acts.length > at && typeof acts[at] === "string" ? acts[at] : "";
    return { kind: "activate", call: "Activate", args: [p, item.id, action], close: true };
}

// The text to put on the clipboard from calc's Activate reply ({"copy": ...}), or null.
function copyValue(reply) {
    if (!reply || typeof reply !== "object" || reply.copy === undefined || reply.copy === null)
        return null;
    return String(reply.copy);
}

// An icon is an icon-theme name or an absolute local path, never a URL.
// Returns {theme: name} (resolve with Quickshell.iconPath) or {path: "file://..."}.
function iconRef(icon) {
    if (typeof icon === "string") {
        if (/^[A-Za-z0-9._-]+$/.test(icon) && !/^\.+$/.test(icon))
            return { theme: icon };
        if (icon.charAt(0) === "/" && icon.charAt(1) !== "/")
            return { path: "file://" + icon.split("/").map(encodeURIComponent).join("/") };
    }
    return { theme: DEFAULT_ICON };
}

// Whether an Image may load `url` with asynchronous: true. Only files and Quickshell's
// image-data provider (qsimage) are safe off the GUI thread. image://icon runs QIcon on
// the image reader thread, which races QIcon on the GUI thread and can crash the shell
// (seen in noti-fi's notifd on Qt 6.12, Quickshell 0.3.2).
function asyncImageOk(url) {
    var s = String(url || "");
    return s.indexOf("file://") === 0 || s.indexOf("image://qsimage/") === 0;
}

// The "No emoji provider installed" hint: a `:` query with text, the provider deadline has
// passed, and no external provider answered for this generation.
function showEmojiHint(query, gotExternal, deadlinePassed) {
    if (classify(query) !== "emoji")
        return false;
    var rest = String(query).trim().slice(1).trim();
    return rest !== "" && !!deadlinePassed && !gotExternal;
}

// Plain copies of DesktopEntry objects in the shape rank.searchApps expects. `hidden` (optional)
// maps ids StaleApps found stale to true: those come back noDisplay, like NoDisplay=true entries.
function appEntries(list, hidden) {
    var out = [];
    var l = list || [];
    for (var i = 0; i < l.length; i++) {
        var d = l[i];
        if (!d)
            continue;
        var kw = d.keywords;
        var keywords = typeof kw === "string"
            ? kw.split(/[;,]/).map(function (k) { return k.trim(); })
                .filter(function (k) { return k !== ""; })
            : (kw && kw.length !== undefined ? Array.prototype.slice.call(kw) : []);
        var id = String(d.id || "");
        out.push({ id: id, name: String(d.name || ""),
                   genericName: String(d.genericName || ""), comment: String(d.comment || ""),
                   icon: String(d.icon || ""), keywords: keywords, noDisplay: !!d.noDisplay || !!(hidden && hidden[id] === true) });
    }
    return out;
}

// The strip over the terminal docked under look=see>do_: what is running in it, or what Enter
// does next. `name` is the terminal's, `tabs` whether a command opens a tab in it (else a new
// window), `state` the run's ("" | "sending" | "sent"), `run` whether a `>` command is typed.
function dockText(name, tabs, state, run) {
    var where = tabs ? "a new tab of " + name : "a new " + name + " window";
    if (state === "sending")
        return "Opening " + where + "…";
    if (state === "sent")
        return "Running in " + name + " below. Click it to type there; Esc tucks it away.";
    if (run)
        return "Enter runs it in " + where;
    return name + " is below. Type > and a command to run it in " + where + ".";
}
