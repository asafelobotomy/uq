.pragma library

// The clipboard history (uqlip) as the popup and the island use it. Pure: no Qt calls.

// `uqctl clip list --json`: an array of entries, pinned first then newest first. Returns the
// entries that are well formed as { id, kind, bytes, created (unix s), pinned, preview, path };
// null when the text isn't such a list.
function parseList(text) {
    var d;
    try {
        d = JSON.parse(text);
    } catch (e) {
        return null;
    }
    if (!Array.isArray(d))
        return null;
    var out = [];
    d.forEach(function (e) {
        if (!e || typeof e.id !== "number" || (e.kind !== "text" && e.kind !== "image"))
            return;
        out.push({
            id: e.id,
            kind: e.kind,
            bytes: typeof e.bytes === "number" ? e.bytes : 0,
            created: typeof e.created === "number" ? e.created : 0,
            pinned: e.pinned === true,
            preview: typeof e.preview === "string" ? e.preview : "",
            path: e.kind === "image" && typeof e.path === "string" ? e.path : ""
        });
    });
    return out;
}

// A line of `uqctl clip watch`: { paused, enabled, count }; null when it isn't a state line.
function parseState(line) {
    var d;
    try {
        d = JSON.parse(line);
    } catch (e) {
        return null;
    }
    if (!d || typeof d !== "object" || d.event !== "state")
        return null;
    return {
        paused: d.paused === true,
        enabled: d.enabled !== false,
        count: typeof d.count === "number" ? d.count : 0,
        popup: popupPlace(d.popup)
    };
}

// Where the history opens: "island" (a dropdown from the bar's Clipboard island) or "centre"
// (the default, and what any other value means).
function popupPlace(value) {
    return value === "island" ? "island" : "centre";
}

// The left edge of a dropdown `width` wide under an island at `x`, kept `gap` from the sides of
// a screen `screenWidth` wide.
function dropX(x, width, screenWidth, gap) {
    return Math.max(gap, Math.min(Math.round(x), screenWidth - width - gap));
}

// Entries whose text contains `query` (any case); all of them for a blank query.
function filter(entries, query) {
    var q = String(query || "").trim().toLowerCase();
    if (q === "")
        return entries;
    return entries.filter(function (e) { return e.preview.toLowerCase().indexOf(q) >= 0; });
}

// look=see>do_'s Clipboard rows: texts that contain what was typed (3 characters or more), at
// most `limit`. They never lead the results, so Enter on a half-typed word can't copy something.
function results(entries, query, now, limit) {
    var q = String(query || "").trim();
    if (q.length < 3)
        return [];
    return filter(entries || [], q).filter(function (e) { return e.kind === "text"; })
        .slice(0, limit === undefined ? 3 : limit).map(function (e) {
            var a = age(e.created, now);
            return { id: String(e.id), title: label(e, 120), icon: "edit-paste", score: 0.3, noTop: true,
                     subtitle: a === "now" ? "Copied just now" : "Copied " + a + " ago" };
        });
}

// One line for a row: whitespace collapsed, cut at `max` characters. Images: what they are.
function label(e, max) {
    if (e.kind === "image")
        return "Image  " + sizeText(e.bytes);
    var t = e.preview.replace(/\s+/g, " ").trim();
    var m = max || 120;
    return t.length > m ? t.slice(0, m - 1) + "…" : t;
}

function sizeText(n) {
    if (n < 1024)
        return n + " B";
    if (n < 1024 * 1024)
        return (n / 1024).toFixed(0) + " KB";
    return (n / 1024 / 1024).toFixed(1) + " MB";
}

// "now", "5m", "3h", "2d" since `created` (unix seconds), at `now` (unix seconds).
function age(created, now) {
    var s = Math.max(0, Math.floor(now - created));
    if (s < 60)
        return "now";
    if (s < 3600)
        return Math.floor(s / 60) + "m";
    if (s < 86400)
        return Math.floor(s / 3600) + "h";
    return Math.floor(s / 86400) + "d";
}

// The heading over row `i`: "Pinned" over the first entry when it is pinned and "Recent" over the
// first one after those; "" for every other row, and for all of them when nothing is pinned.
function heading(rows, i) {
    if (rows.length === 0 || !rows[0].pinned || !rows[i])
        return "";
    if (i === 0)
        return "Pinned";
    return !rows[i].pinned && rows[i - 1].pinned ? "Recent" : "";
}

// How tall the list is with all of `rows` in it, headings and the gaps between rows included.
function listHeight(rows, rowHeight, imageHeight, headingHeight, spacing) {
    var h = 0;
    for (var i = 0; i < rows.length; i++)
        h += (rows[i].kind === "image" ? imageHeight : rowHeight)
            + (heading(rows, i) !== "" ? headingHeight : 0) + (i > 0 ? spacing : 0);
    return h;
}

// What the preview says about an entry: "Text, 214 B, 4m ago".
function details(e, now) {
    if (!e)
        return "";
    var a = age(e.created, now);
    return (e.kind === "image" ? "Image, " : "Text, ") + sizeText(e.bytes) + ", "
        + (a === "now" ? "just now" : a + " ago");
}

// The line beside the popup's title: whether copies are being kept, or how many are, or how many
// match the search. "" while uqlip isn't running (the list's place says so).
function status(state, query, matches) {
    if (!state.connected)
        return "";
    if (!state.enabled)
        return "History is off";
    if (state.paused)
        return "Paused, new copies aren't kept";
    if (String(query || "").trim() !== "")
        return matches === 1 ? "1 match" : matches + " matches";
    return state.count === 1 ? "1 item" : state.count + " items";
}

// The highlighted row after moving by `delta`, kept inside 0..count-1 (-1 when there are none).
function move(index, delta, count) {
    if (count <= 0)
        return -1;
    return Math.max(0, Math.min(count - 1, index + delta));
}

// Island tooltip/accessible text.
function summary(state) {
    if (!state || !state.enabled)
        return "Clipboard history is off";
    if (state.paused)
        return "Clipboard history is paused";
    return state.count === 1 ? "1 item in the clipboard history" : state.count + " items in the clipboard history";
}

// How long to wait before starting `uqctl clip watch` again after `misses` watches in a row that
// ended without a snapshot (uqlip not running): 5, 10, 30 s, then every 60 s.
function retryDelayMs(misses) {
    var steps = [5000, 10000, 30000, 60000];
    return steps[Math.max(0, Math.min(steps.length - 1, misses | 0))];
}

// Window classes that paste with Ctrl+Shift+V instead of Ctrl+V (terminals).
var TERMINALS = ["kitty", "alacritty", "foot", "footclient", "wezterm", "org.wezfurlong.wezterm",
    "konsole", "org.kde.konsole", "gnome-terminal", "gnome-terminal-server", "xterm", "urxvt",
    "terminator", "tilix", "st", "st-256color", "ghostty", "com.mitchellh.ghostty", "kyko",
    "org.kde.yakuake", "yakuake", "lxterminal", "xfce4-terminal", "cool-retro-term"];

// The `hyprctl dispatch sendshortcut` argument that pastes into a window of class `cls`.
function pasteShortcut(cls) {
    var c = String(cls || "").toLowerCase();
    return TERMINALS.indexOf(c) >= 0 ? "CTRL SHIFT,V," : "CTRL,V,";
}

// The row for Ctrl+<digit> (1..9): index 0..8, or -1 for any other key text.
function indexForDigit(text) {
    return /^[1-9]$/.test(String(text)) ? Number(text) - 1 : -1;
}

// What a full-text preview shows: the text cut at `max` characters, line breaks kept.
function previewText(text, max) {
    var t = String(text || "").replace(/\r/g, "");
    var m = max || 600;
    return t.length > m ? t.slice(0, m - 1) + "…" : t;
}
