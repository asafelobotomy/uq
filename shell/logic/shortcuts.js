.pragma library

// The shortcut guide (Super+/): every shortcut that is on, from uqd's ListBinds, so it shows the
// keys as you have set them. Pure data in, data out; shell/keys/ draws it.

// "Super + Shift + 1" → ["Super", "Shift", "1"]. Super tapped alone reads "Super + Super key": one
// key.
function caps(text) {
    var keys = String(text || "").split(" + ").filter(function (s) { return s !== ""; });
    return keys.length === 2 && keys[1] === keys[0] + " key" ? [keys[0]] : keys;
}

// Rows that only differ in a number or a direction are one line: ten workspaces, four arrows.
var FAMILIES = [
    { ids: /^uq\.ws\.focus\.\d+$/, label: "Go to workspace 1 to 10", last: "1 … 0" },
    { ids: /^uq\.ws\.move\.\d+$/, label: "Move the window to workspace 1 to 10", last: "1 … 0" },
    { ids: /^uq\.focus\.(left|right|up|down)$/, label: "Focus the window on that side", last: "Arrow keys" },
    { ids: /^uq\.window\.(column\.(left|right)|move\.(up|down))$/, label: "Move the window that way", last: "Arrow keys" }
];

// The family's rows as one, when all of them are on, unchanged and in the same modifiers.
function _family(f, rows) {
    var mine = rows.filter(function (r) { return f.ids.test(r.id); });
    var want = f.last === "Arrow keys" ? 4 : 10;
    if (mine.length !== want || mine.some(function (r) { return r.own; }))
        return null;
    var keys = mine[0].keys.slice(0, -1);
    return { id: mine[0].id, label: f.label, keys: keys.concat([f.last]), own: false,
             words: mine.map(function (r) { return r.words; }).join(" ") };
}

// Groups to show, in ListBinds' order: [{ label, rows: [{ id, label, keys, own, words }] }]. `own`
// marks keys you changed or added. Shortcuts that are off or have no keys are left out, and so are
// groups with nothing in them.
function groups(list) {
    var binds = list && Array.isArray(list.binds) ? list.binds : [];
    var defs = list && Array.isArray(list.groups) ? list.groups : [];
    var rows = binds.filter(function (b) {
        return b && b.enabled !== false && typeof b.combo_text === "string" && b.combo_text !== "";
    }).map(function (b) {
        var label = String(b.name || b.label || b.action_text || "");
        return { id: String(b.id || ""), group: String(b.group || "custom"), label: label,
                 keys: caps(b.combo_text), own: b.is_default !== true,
                 words: (label + " " + b.combo_text).toLowerCase() };
    });
    ((list && Array.isArray(list.user_lua)) ? list.user_lua : []).forEach(function (m) {
        if (m && m.combo_text)
            rows.push({ id: "line" + m.line, group: "custom", label: String(m.text || "From user.lua"),
                        keys: caps(m.combo_text), own: true,
                        words: (String(m.text || "") + " " + m.combo_text).toLowerCase() });
    });
    FAMILIES.forEach(function (f) {
        var one = _family(f, rows);
        if (one === null)
            return;
        var at = rows.findIndex(function (r) { return f.ids.test(r.id); });
        one.group = rows[at].group;
        rows.splice(at, 0, one);
        rows = rows.filter(function (r) { return r === one || !f.ids.test(r.id); });
    });
    return defs.map(function (g) {
        return { label: String(g.label || ""), rows: rows.filter(function (r) { return r.group === g.id; }) };
    }).filter(function (g) { return g.rows.length > 0; });
}

// The groups with only the rows that have every word of `query` in their name or keys.
function filter(gs, query) {
    var words = String(query || "").toLowerCase().replace(/\+/g, " ").split(/\s+/)
        .filter(function (w) { return w !== ""; });
    if (words.length === 0)
        return gs;
    return gs.map(function (g) {
        return { label: g.label, rows: g.rows.filter(function (r) {
            return words.every(function (w) { return r.words.indexOf(w) >= 0; });
        }) };
    }).filter(function (g) { return g.rows.length > 0; });
}

// The groups laid out in `n` columns as even in height as they go: [[group, …], …]. A group taller
// than a column's share goes on in the next one, under its name again.
function columns(gs, n) {
    var cols = Math.max(1, Math.floor(n) || 1);
    var HEAD = 2;
    var total = gs.reduce(function (t, g) { return t + g.rows.length + HEAD; }, 0);
    var share = Math.max(8, Math.ceil(total / cols) + 1);
    var out = [[]], used = 0;
    gs.forEach(function (g) {
        var left = g.rows.slice(), first = true;
        while (left.length > 0) {
            var room = share - used - HEAD;
            // Not two lonely lines at the foot of a column.
            if (used > 0 && room < Math.min(3, left.length) && out.length < cols) {
                out.push([]);
                used = 0;
                continue;
            }
            var take = out.length < cols ? Math.min(left.length, room) : left.length;
            out[out.length - 1].push({ label: g.label, more: !first, rows: left.slice(0, take) });
            left = left.slice(take);
            used += take + HEAD;
            first = false;
        }
    });
    return out;
}
