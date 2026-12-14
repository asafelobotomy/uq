.pragma library

// look=see>do_'s calculator panel: its keys, what a click on one does to the text in the search
// field, which key a typed character lights up, and how the sum is shown. Pure data in, data out;
// the sum itself is worked out by the bridge (uqctl's calc.rs), never here.

// The keys, row by row: the scientific block on the left, the number pad on the right. `id` is
// unique; `put` is the text a click types; `keys` are the typed characters that light it;
// `word` lights it when that word has just been typed; `act` is clear/back/equals.
var SCI = [
    [{ id: "(", label: "(", put: "(" }, { id: ")", label: ")", put: ")" }, { id: "^", label: "xʸ", put: "^" }],
    [{ id: "sqrt", label: "√", put: "sqrt(", keys: ["√"], word: "sqrt" },
     { id: "sq", label: "x²", put: "^2", keys: ["²"] }, { id: "!", label: "n!", put: "!" }],
    [{ id: "sin", label: "sin", put: "sin(", word: "sin" }, { id: "cos", label: "cos", put: "cos(", word: "cos" },
     { id: "tan", label: "tan", put: "tan(", word: "tan" }],
    [{ id: "ln", label: "ln", put: "ln(", word: "ln" }, { id: "log", label: "log", put: "log(", word: "log" },
     { id: "pi", label: "π", put: "pi", keys: ["π"], word: "pi" }],
    [{ id: "e", label: "e", put: "e" }, { id: "ans", label: "ans", put: "ans", word: "ans" },
     { id: "hex", label: "hex", put: " in hex", word: "hex" }]
];
var PAD = [
    [{ id: "clear", label: "C", act: "clear" }, { id: "back", label: "⌫", act: "back" },
     { id: "%", label: "%", put: "%" }, { id: "/", label: "÷", put: "/", keys: ["÷"] }],
    [{ id: "7", label: "7", put: "7" }, { id: "8", label: "8", put: "8" }, { id: "9", label: "9", put: "9" },
     { id: "*", label: "×", put: "*", keys: ["×"] }],
    [{ id: "4", label: "4", put: "4" }, { id: "5", label: "5", put: "5" }, { id: "6", label: "6", put: "6" },
     { id: "-", label: "−", put: "-", keys: ["−"] }],
    [{ id: "1", label: "1", put: "1" }, { id: "2", label: "2", put: "2" }, { id: "3", label: "3", put: "3" },
     { id: "+", label: "+", put: "+" }],
    [{ id: "0", label: "0", put: "0" }, { id: ".", label: ".", put: "." }, { id: "mod", label: "mod", put: " mod ", word: "mod" },
     { id: "equals", label: "=", act: "equals" }]
];

function _all() {
    var out = [];
    [SCI, PAD].forEach(function (block) {
        block.forEach(function (row) { row.forEach(function (k) { out.push(k); }); });
    });
    return out;
}

function key(id) {
    var all = _all();
    for (var i = 0; i < all.length; i++)
        if (all[i].id === id)
            return all[i];
    return null;
}

// The key a key press lights: `text` is what it types, `name` the key ("Backspace", "Enter",
// "Delete" or ""). "" when no key on the pad matches.
function keyFor(text, name) {
    if (name === "Backspace")
        return "back";
    if (name === "Enter")
        return "equals";
    var t = String(text === undefined || text === null ? "" : text);
    if (t === "")
        return "";
    if (t === "=")
        return "equals";
    var all = _all();
    for (var i = 0; i < all.length; i++) {
        var k = all[i];
        if ((k.keys && k.keys.indexOf(t) >= 0) || (k.put === t && t.length === 1))
            return k.id;
    }
    return "";
}

// The key a word just typed lights: `sin` once `si` became `sin`. "" for anything else.
function wordKey(before, after) {
    var a = String(after || "").toLowerCase(), b = String(before || "").toLowerCase();
    if (a.length <= b.length || a.indexOf(b) !== 0)
        return "";
    var all = _all();
    var best = "";
    var bestLen = 0;
    for (var i = 0; i < all.length; i++) {
        var w = all[i].word;
        if (!w || a.length < w.length || a.slice(a.length - w.length) !== w)
            continue;
        // A whole word: not `asin` lighting sin, and only when it was just finished.
        var at = a.length - w.length;
        if (at > 0 && /[a-z]/.test(a.charAt(at - 1)))
            continue;
        if (w.length > bestLen) {
            best = all[i].id;
            bestLen = w.length;
        }
    }
    return best;
}

// A click on key `id` with the field holding `text` and the cursor at `cursor`:
// { text, cursor } for the field afterwards. The calculator stays open, so the text always
// starts with `=` once the panel has changed it (`7` alone would be a search). `result` is the
// answer shown (for =). null when the key does nothing.
function press(id, text, cursor, result) {
    var k = key(id);
    if (!k)
        return null;
    var t = String(text === undefined || text === null ? "" : text);
    var c = Math.max(0, Math.min(Number(cursor) >= 0 ? Number(cursor) : t.length, t.length));
    var out;
    if (k.act === "clear") {
        out = { text: "=", cursor: 1 };
    } else if (k.act === "back") {
        if (c === 0)
            return null;
        var cut = t.charAt(0) === "=" && c === 1 ? 0 : 1;
        out = { text: t.slice(0, c - cut) + t.slice(c), cursor: c - cut };
    } else if (k.act === "equals") {
        var r = String(result === undefined || result === null ? "" : result);
        if (r === "")
            return null;
        out = { text: "=" + r, cursor: r.length + 1 };
    } else {
        out = { text: t.slice(0, c) + k.put + t.slice(c), cursor: c + k.put.length };
    }
    if (out.text.trim().charAt(0) !== "=") {
        out.text = "=" + out.text;
        out.cursor += 1;
    }
    return out;
}

// The sum as people write it: × ÷ − √ π, without the leading `=`.
function pretty(expr) {
    var s = String(expr === undefined || expr === null ? "" : expr).trim();
    if (s.charAt(0) === "=")
        s = s.slice(1).trim();
    // A minus in an exponent (1e-3) stays as typed.
    return s.replace(/\*\*/g, "^").replace(/\*/g, "×").replace(/\//g, "÷")
        .replace(/(\de)-/g, "$1\u0001").replace(/-/g, "−").replace(/\u0001/g, "-")
        .replace(/sqrt/g, "√").replace(/\bpi\b/g, "π");
}

// The calculator row in a group list ({provider: "calc"}), or null.
function row(groups) {
    var gs = groups || [];
    for (var g = 0; g < gs.length; g++)
        if (gs[g] && gs[g].provider === "calc" && gs[g].items && gs[g].items.length > 0)
            return gs[g].items[0];
    return null;
}
