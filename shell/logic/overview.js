.pragma library

// The overview (Super+Tab): every workspace as a card with its windows' pictures. Which cards
// there are, how the cards and the pictures are laid out, what the search keeps and where the
// arrow keys go. Pure functions; shell/overview/ reads Hyprland and draws them.

var MIN_ASPECT = 0.4, MAX_ASPECT = 3.2;
// The highest workspace the "new workspace" card offers.
var LAST_WORKSPACE = 99;

// The cards, from the windows ({ address, title, cls, ws, wsName, x, y, w, h, minimised }), the
// workspaces ([{ id, monitor }]) and the focused one's id:
//   { key, id, kind, label, monitor, focused, wins }
// kind "space" is a workspace with windows, or the focused one; "minimised" holds the minimised
// windows; "new" is the lowest workspace not shown yet. Special workspaces are left out. Windows
// go in reading order: left to right, then down.
function cards(wins, spaces, focusedId) {
    var byId = {}, minimised = [], monitors = {};
    (spaces || []).forEach(function (s) { if (s && s.id > 0) monitors[s.id] = s.monitor || ""; });
    (wins || []).forEach(function (w) {
        if (!w || !w.address)
            return;
        if (w.minimised)
            minimised.push(w);
        else if (w.ws > 0 && String(w.wsName || "").indexOf("special:") !== 0)
            (byId[w.ws] = byId[w.ws] || []).push(w);
    });
    if (focusedId > 0 && !byId[focusedId])
        byId[focusedId] = [];
    var ids = Object.keys(byId).map(Number).sort(function (a, b) { return a - b; });
    var out = ids.map(function (id) {
        return { key: "ws" + id, id: id, kind: "space", label: "Workspace " + id,
                 monitor: monitors[id] || "", focused: id === focusedId,
                 wins: byId[id].slice().sort(reading) };
    });
    if (minimised.length > 0)
        out.push({ key: "minimised", id: 0, kind: "minimised", label: "Minimised", monitor: "",
                   focused: false, wins: minimised.slice().sort(reading) });
    var free = 1;
    while (byId[free])
        free++;
    if (free <= LAST_WORKSPACE)
        out.push({ key: "new", id: free, kind: "new", label: "New workspace " + free, monitor: "",
                   focused: false, wins: [] });
    return out;
}

function reading(a, b) {
    return (a.x || 0) - (b.x || 0) || (a.y || 0) - (b.y || 0)
        || String(a.address).localeCompare(String(b.address));
}

// The cards with only the windows that match every word typed (title or app); cards left empty
// go. No words: the cards as they are.
function filter(list, query) {
    var words = String(query || "").toLowerCase().split(/\s+/).filter(function (t) { return t !== ""; });
    if (words.length === 0)
        return list;
    var out = [];
    list.forEach(function (c) {
        var kept = c.wins.filter(function (w) {
            var text = (String(w.title || "") + " " + String(w.cls || "")).toLowerCase();
            return words.every(function (t) { return text.indexOf(t) >= 0; });
        });
        if (kept.length > 0) {
            var copy = {};
            for (var k in c)
                copy[k] = c[k];
            copy.wins = kept;
            out.push(copy);
        }
    });
    return out;
}

// How `n` cards of a screen's shape (`aspect`, width over height) with `head` px of title fill
// w x h: { cols, cardW, cardH }, the columns that make them biggest. No card is wider than
// MAX_CARD of the board, so a search down to one window doesn't fill the screen with it.
var MAX_CARD = 0.55;
function grid(n, w, h, gap, aspect, head) {
    var best = { cols: 1, cardW: 0, cardH: 0 };
    for (var cols = 1; cols <= Math.max(1, n); cols++) {
        var rows = Math.ceil(Math.max(1, n) / cols);
        var cw = (w - gap * (cols - 1)) / cols, ch = (h - gap * (rows - 1)) / rows;
        cw = Math.min(cw, (ch - head) * aspect, w * MAX_CARD);
        if (cw > best.cardW)
            best = { cols: cols, cardW: Math.floor(cw), cardH: Math.floor(cw / aspect + head) };
    }
    return best;
}

function aspectOf(w) {
    var a = w && w.w > 0 && w.h > 0 ? w.w / w.h : 1.6;
    return Math.max(MIN_ASPECT, Math.min(MAX_ASPECT, a));
}

// Where a card's windows go in w x h, as rects { x, y, w, h } in the windows' order: rows of one
// height, the number of rows that makes them biggest, each row and the whole centred.
function fit(wins, w, h, gap) {
    var n = wins.length;
    if (n === 0 || w <= 0 || h <= 0)
        return [];
    var aspects = wins.map(aspectOf), best = null;
    for (var rows = 1; rows <= n; rows++) {
        var per = Math.ceil(n / rows);
        if (Math.ceil(n / per) !== rows)
            continue;
        var rh = (h - gap * (rows - 1)) / rows;
        for (var r = 0; r < rows; r++) {
            var part = aspects.slice(r * per, (r + 1) * per);
            var sum = part.reduce(function (a, b) { return a + b; }, 0);
            rh = Math.min(rh, (w - gap * (part.length - 1)) / sum);
        }
        if (!best || rh > best.rh)
            best = { rows: rows, per: per, rh: rh };
    }
    var rowH = Math.max(1, Math.floor(best.rh)), out = [];
    var top = (h - rowH * best.rows - gap * (best.rows - 1)) / 2;
    for (var i = 0; i < best.rows; i++) {
        var row = aspects.slice(i * best.per, (i + 1) * best.per);
        var width = row.reduce(function (a, b) { return a + Math.floor(b * rowH); }, 0) + gap * (row.length - 1);
        var x = (w - width) / 2;
        row.forEach(function (a) {
            var ww = Math.max(1, Math.floor(a * rowH));
            out.push({ x: Math.round(x), y: Math.round(top + i * (rowH + gap)), w: ww, h: rowH });
            x += ww + gap;
        });
    }
    return out;
}

// What the keyboard steps through, in order: each window, and each card that has none (to go to
// an empty workspace or a new one). { kind: "win"|"space", card, win, rect }, the rects in the
// board's coordinates (`layout` as from grid(), the pictures inset by `pad` under `head`).
function items(list, layout, gap, pad, head) {
    var out = [];
    list.forEach(function (c, i) {
        var o = origin(i, layout, gap);
        if (c.wins.length === 0) {
            out.push({ kind: "space", card: i, win: null,
                       rect: { x: o.x, y: o.y, w: layout.cardW, h: layout.cardH } });
            return;
        }
        var rects = fit(c.wins, layout.cardW - pad * 2, layout.cardH - head - pad, pad);
        c.wins.forEach(function (w, j) {
            // No room at all while the board is still being laid out.
            var r = rects[j] || { x: 0, y: 0, w: 0, h: 0 };
            out.push({ kind: "win", card: i, win: w,
                       rect: { x: o.x + pad + r.x, y: o.y + head + r.y, w: r.w, h: r.h } });
        });
    });
    return out;
}

function origin(i, layout, gap) {
    return { x: (i % layout.cols) * (layout.cardW + gap),
             y: Math.floor(i / layout.cols) * (layout.cardH + gap) };
}

// Where the highlight starts: the window used before the focused one (as Alt+Tab does), else
// the first. `order` is the addresses, most recently used first.
function start(list, order) {
    for (var k = 1; k < order.length; k++)
        for (var i = 0; i < list.length; i++)
            if (list[i].win && !list[i].win.minimised && list[i].win.address === order[k])
                return i;
    return list.length > 0 ? 0 : -1;
}

// One step from `i`: "next" and "prev" wrap through the list; an arrow goes to the nearest item
// that way (the one most in line wins a tie), and stays put when there is none.
function step(list, i, how) {
    var n = list.length;
    if (n === 0)
        return -1;
    if (i < 0 || i >= n)
        return 0;
    if (how === "next")
        return (i + 1) % n;
    if (how === "prev")
        return (i - 1 + n) % n;
    var a = list[i].rect, across = how === "left" || how === "right";
    var sign = how === "right" || how === "down" ? 1 : -1;
    var mid = function (r) { return across ? r.x + r.w / 2 : r.y + r.h / 2; };
    var best = -1, bestScore = Infinity;
    for (var j = 0; j < n; j++) {
        var b = list[j].rect, ahead = (mid(b) - mid(a)) * sign;
        if (j === i || ahead <= 1)
            continue;
        // How far apart they are sideways: 0 while they overlap.
        var side = across ? Math.max(0, Math.max(a.y, b.y) - Math.min(a.y + a.h, b.y + b.h))
                          : Math.max(0, Math.max(a.x, b.x) - Math.min(a.x + a.w, b.x + b.w));
        var off = across ? Math.abs(b.y + b.h / 2 - a.y - a.h / 2) : Math.abs(b.x + b.w / 2 - a.x - a.w / 2);
        var score = ahead + side * 4 + off * 0.1;
        if (score < bestScore) {
            best = j;
            bestScore = score;
        }
    }
    return best >= 0 ? best : i;
}

// The card at a point of the board, or -1.
function cardAt(n, layout, gap, x, y) {
    for (var i = 0; i < n; i++) {
        var o = origin(i, layout, gap);
        if (x >= o.x && x < o.x + layout.cardW && y >= o.y && y < o.y + layout.cardH)
            return i;
    }
    return -1;
}

// The bridge call that moves window `win` to card `card`, as [name, args]; null when it is there
// already or can't go there.
function moveCall(win, card) {
    if (!win || !card)
        return null;
    if (card.kind === "minimised")
        return win.minimised ? null : ["minimise", { address: win.address, from_ws: win.ws }];
    if (win.minimised)
        return ["restore", { address: win.address, to_ws: card.id }];
    return win.ws === card.id ? null : ["move", { address: win.address, workspace: card.id }];
}
