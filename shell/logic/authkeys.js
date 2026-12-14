.pragma library
.import "osk.js" as K

// The lock and login screens' on-screen keyboard (auth/AuthKeys.qml). Unlike the desktop's, it
// types straight into a field of its own window: no uqpad, no virtual keyboard, nothing that
// reaches the session behind the lock. The letter and sign rows are the desktop keyboard's
// (logic/osk.js); the bottom row keeps only what a password needs.
//
// A key is { id, label, w, kind, key } as in osk.js, with kind "edit" for the keys this file
// handles itself (key: "left", "right", "bksp", "enter").

var UNITS = 10;

function edit(id, label, w) {
    return { id: id, label: label, w: w, kind: "edit", key: id };
}

// The rows to draw. `state` is { signs: bool, shift: 0 | 1 | 2 } (2 is caps lock).
function rows(state) {
    var signs = !!(state && state.signs);
    var up = !signs && !!(state && state.shift > 0);
    var src = signs ? K.SIGNS : K.LETTERS;
    var r = [0, 1, 2, 3].map(function (i) { return K.chars(src[i], up, signs); });
    return r.concat([[
        { id: "shift", label: "⇧", w: 1.25, kind: "shift", key: "" },
        { id: "layer", label: signs ? "ABC" : "#+=", w: 1.25, kind: "layer", key: "" },
        { id: "space", label: "", w: 3.5, kind: "char", key: " " },
        edit("left", "←", 1),
        edit("right", "→", 1),
        edit("bksp", "⌫", 1),
        edit("enter", "⏎", 1)
    ]]);
}

// What pressing `key` does to a field holding `text` with the cursor at `pos`, given `state`
// ({ signs, shift }) and the field's `max` length. Returns { text, pos, state, accept }.
function press(key, text, pos, state, max) {
    var s = { signs: !!state.signs, shift: state.shift || 0 };
    var t = String(text || "");
    var p = Math.max(0, Math.min(t.length, pos | 0));
    var accept = false;
    if (!key)
        return { text: t, pos: p, state: s, accept: false };
    if (key.kind === "shift")
        s.shift = (s.shift + 1) % 3;
    else if (key.kind === "layer")
        s.signs = !s.signs;
    else if (key.kind === "char") {
        if (!(max > 0) || t.length < max) {
            t = t.slice(0, p) + key.key + t.slice(p);
            p += key.key.length;
        }
        if (s.shift === 1)
            s.shift = 0;
    } else if (key.key === "bksp") {
        if (p > 0) {
            t = t.slice(0, p - 1) + t.slice(p);
            p -= 1;
        }
    } else if (key.key === "left")
        p = Math.max(0, p - 1);
    else if (key.key === "right")
        p = Math.min(t.length, p + 1);
    else if (key.key === "enter")
        accept = true;
    return { text: t, pos: p, state: s, accept: accept };
}

// A key the keyboard's own focus should type as text: one printable character, no Ctrl/Alt/Meta.
function typed(text, modifiers) {
    if (typeof text !== "string" || text.length !== 1)
        return false;
    if (modifiers & (0x04000000 | 0x08000000 | 0x10000000))
        return false;
    var c = text.charCodeAt(0);
    return c >= 0x20 && c !== 0x7f;
}

// Whether an automatic "show" from the controller should open the keyboard: not once the person
// put it away for this field, and not while it is up already.
function autoOpens(open, dismissed) {
    return !open && !dismissed;
}
