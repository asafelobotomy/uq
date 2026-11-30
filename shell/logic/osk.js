.pragma library

// The on-screen keyboard's keys and how the highlight moves over them. Pure: Osk.qml draws what
// this returns and uqpad types it.
//
// A key is { id, label, w, kind, key } where `w` is its width in key units and `kind` one of:
//   "char"   types `key` (one character; uqpad finds it on the US layout or types it as is)
//   "key"    presses the named key (`key` is its xkb name: Return, BackSpace, Left, …)
//   "shift"  the next character is its capital or upper sign; twice keeps it on (caps lock)
//   "mod"    Ctrl, Alt or Super held for the next key (`key` is "ctrl", "alt" or "super")
//   "layer"  switches between letters and signs

var UNITS = 12;

// Each row of the letters layer: plain and shifted characters, pair by pair.
var LETTERS = [
    ["1!", "2@", "3#", "4$", "5%", "6^", "7&", "8*", "9(", "0)"],
    ["qQ", "wW", "eE", "rR", "tT", "yY", "uU", "iI", "oO", "pP"],
    ["aA", "sS", "dD", "fF", "gG", "hH", "jJ", "kK", "lL", "'\""],
    ["zZ", "xX", "cC", "vV", "bB", "nN", "mM", ",<", ".>", "/?"]
];
// The signs layer has no shifted half.
var SIGNS = [
    ["!", "@", "#", "$", "%", "^", "&", "*", "(", ")"],
    ["`", "~", "\\", "|", "{", "}", "[", "]", "<", ">"],
    ["-", "_", "=", "+", ":", ";", "\"", "£", "€", "¥"],
    ["°", "§", "±", "×", "÷", "…", "–", "¿", "¡", "?"]
];

function named(id, label, w, key) {
    return { id: id, label: label, w: w, kind: "key", key: key };
}

function chars(row, shifted, signs) {
    return row.map(function (pair) {
        var c = signs ? pair : pair.charAt(shifted ? 1 : 0);
        return { id: "c:" + c, label: c, w: 1, kind: "char", key: c };
    });
}

// The rows to draw. `state` is { signs: bool, shift: 0 | 1 | 2 } (2 is caps lock).
function rows(state) {
    var signs = !!(state && state.signs);
    var up = !signs && !!(state && state.shift > 0);
    var src = signs ? SIGNS : LETTERS;
    var r = [0, 1, 2, 3].map(function (i) { return chars(src[i], up, signs); });
    return [
        [named("esc", "Esc", 1, "Escape")].concat(r[0], [named("bksp", "⌫", 1, "BackSpace")]),
        [named("tab", "Tab", 1, "Tab")].concat(r[1], [named("del", "Del", 1, "Delete")]),
        [{ id: "shift", label: "⇧", w: 1, kind: "shift", key: "" }].concat(r[2], [named("enter", "⏎", 1, "Return")]),
        [{ id: "layer", label: signs ? "ABC" : "#+=", w: 1, kind: "layer", key: "" }].concat(r[3],
            [named("up", "↑", 1, "Up")]),
        [
            { id: "ctrl", label: "Ctrl", w: 1.25, kind: "mod", key: "ctrl" },
            { id: "super", label: "Super", w: 1.25, kind: "mod", key: "super" },
            { id: "alt", label: "Alt", w: 1.25, kind: "mod", key: "alt" },
            { id: "space", label: "", w: 5.25, kind: "char", key: " " },
            named("left", "←", 1, "Left"),
            named("down", "↓", 1, "Down"),
            named("right", "→", 1, "Right")
        ]
    ];
}

// Where key `col` of `row` starts and ends, in key units.
function span(row, col) {
    var x = 0;
    for (var i = 0; i < col; i++)
        x += row[i].w;
    return { from: x, to: x + row[col].w };
}

// The key of `row` under the middle of the key at `pos` in `fromRow`.
function under(fromRow, col, row) {
    var s = span(fromRow, col), mid = (s.from + s.to) / 2;
    var best = 0, bestGap = Infinity;
    for (var i = 0; i < row.length; i++) {
        var t = span(row, i);
        var gap = mid < t.from ? t.from - mid : (mid > t.to ? mid - t.to : 0);
        if (gap < bestGap) {
            bestGap = gap;
            best = i;
        }
    }
    return best;
}

// Move the highlight from `pos` ({ row, col }) one step `dir` ("up" | "down" | "left" | "right").
// Left and right wrap round the row, up and down wrap round the keyboard.
function move(layout, pos, dir) {
    var n = layout.length;
    var row = Math.max(0, Math.min(n - 1, pos.row));
    var col = Math.max(0, Math.min(layout[row].length - 1, pos.col));
    if (dir === "left" || dir === "right") {
        var len = layout[row].length;
        return { row: row, col: (col + (dir === "left" ? len - 1 : 1)) % len };
    }
    if (dir !== "up" && dir !== "down")
        return { row: row, col: col };
    var to = (row + (dir === "up" ? n - 1 : 1)) % n;
    return { row: to, col: under(layout[row], col, layout[to]) };
}

// The key at `pos`, or null.
function at(layout, pos) {
    var row = layout[pos.row];
    return row && row[pos.col] ? row[pos.col] : null;
}

// What pressing `key` does, given `state` ({ signs, shift, mods: [names] }). Returns
// { state, send } where `send` is null or the request for uqpad, without its "state" field.
function press(key, state) {
    var s = { signs: !!state.signs, shift: state.shift || 0, mods: (state.mods || []).slice() };
    if (key.kind === "shift") {
        s.shift = (s.shift + 1) % 3;
        return { state: s, send: null };
    }
    if (key.kind === "layer") {
        s.signs = !s.signs;
        return { state: s, send: null };
    }
    if (key.kind === "mod") {
        var i = s.mods.indexOf(key.key);
        if (i < 0)
            s.mods.push(key.key);
        else
            s.mods.splice(i, 1);
        return { state: s, send: null };
    }
    var send = { cmd: "key", key: key.key, mods: s.mods.slice() };
    // A named key under Shift is Shift + that key (Shift+Tab goes back a field).
    if (key.kind === "key" && s.shift > 0)
        send.mods.push("shift");
    // One-shot: Shift (unless locked) and the held modifiers let go after the key.
    if (s.shift === 1)
        s.shift = 0;
    s.mods = [];
    return { state: s, send: send };
}

// Keep a floating card of `w` by `h` wholly on a screen of `sw` by `sh`, `pad` from its edges.
function clampPos(x, y, w, h, sw, sh, pad) {
    return {
        x: Math.round(Math.max(pad, Math.min(sw - w - pad, x))),
        y: Math.round(Math.max(pad, Math.min(sh - h - pad, y)))
    };
}

// The stop to go to from stop `index` of `count`, walking the bar "left" or "right" (wrapping).
function barStep(index, count, dir) {
    if (count <= 0)
        return -1;
    if (index < 0 || index >= count)
        return dir === "left" ? count - 1 : 0;
    return (index + (dir === "left" ? count - 1 : 1)) % count;
}

// The bar's stops from every clickable area found on it: `areas` is [{ x, y, w, h, depth }] in
// window pixels. An area that wholly contains another is a catch-all behind it and is left out;
// areas on (almost) the same spot count once. Sorted left to right.
function barStops(areas) {
    var real = areas.filter(function (a) { return a.w >= 6 && a.h >= 6; });
    var leaves = real.filter(function (a) {
        return !real.some(function (b) {
            return b !== a && b.x >= a.x - 1 && b.y >= a.y - 1 && b.x + b.w <= a.x + a.w + 1
                && b.y + b.h <= a.y + a.h + 1 && (b.w < a.w - 2 || b.h < a.h - 2);
        });
    });
    var out = [];
    leaves.sort(function (a, b) { return (a.x + a.w / 2) - (b.x + b.w / 2); });
    leaves.forEach(function (a) {
        var cx = a.x + a.w / 2, last = out[out.length - 1];
        if (!last || Math.abs(cx - (last.x + last.w / 2)) > 5)
            out.push(a);
    });
    return out;
}
