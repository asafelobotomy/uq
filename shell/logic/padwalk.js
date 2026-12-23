.pragma library

// The controller's walk over an open panel (a bar popup, the Control Center, a menu): which
// things in it can be stepped to, and which one a press of the d-pad goes to next. Pure
// functions; shell/osk/PanelWalker.qml finds the areas and moves the pointer.

// The stops among every clickable area found: `areas` is [{ x, y, w, h }] in window pixels, and
// (w, h) the window's size. An area that wholly contains another is a catch-all behind it (a
// click-away backdrop, a row behind its own button) and is left out, as is anything too small
// to hit or scrolled out of sight; areas on (almost) the same spot count once. Sorted top to
// bottom, then left to right.
function stops(areas, w, h) {
    var real = areas.filter(function (a) {
        var cx = a.x + a.w / 2, cy = a.y + a.h / 2;
        return a.w >= 6 && a.h >= 6 && cx >= 0 && cy >= 0 && cx <= w && cy <= h;
    });
    var leaves = real.filter(function (a) {
        return !real.some(function (b) {
            return b !== a && b.x >= a.x - 1 && b.y >= a.y - 1 && b.x + b.w <= a.x + a.w + 1
                && b.y + b.h <= a.y + a.h + 1 && (b.w < a.w - 2 || b.h < a.h - 2);
        });
    });
    leaves.sort(function (a, b) {
        var dy = (a.y + a.h / 2) - (b.y + b.h / 2);
        return Math.abs(dy) > 5 ? dy : (a.x + a.w / 2) - (b.x + b.w / 2);
    });
    var out = [];
    leaves.forEach(function (a) {
        var same = out.some(function (b) {
            return Math.abs((a.x + a.w / 2) - (b.x + b.w / 2)) <= 5 && Math.abs((a.y + a.h / 2) - (b.y + b.h / 2)) <= 5;
        });
        if (!same)
            out.push(a);
    });
    return out;
}

// Where the pointer goes for a stop: its middle, or the handle of a slider (`a.at` is 0..1
// along it), so a click there changes nothing.
function aim(a) {
    return { x: a.x + a.w * (a.at === undefined ? 0.5 : a.at), y: a.y + a.h / 2 };
}

// Whether two points are the same place, give or take what rounding and scaling leave.
function near(a, b) {
    return Math.abs(a.x - b.x) <= 2 && Math.abs(a.y - b.y) <= 2;
}

// The stop nearest the point (x, y), or -1 when there are none.
function nearest(list, x, y) {
    var best = -1, bestD = Infinity;
    for (var i = 0; i < list.length; i++) {
        var c = aim(list[i]);
        var d = (c.x - x) * (c.x - x) + (c.y - y) * (c.y - y);
        if (d < bestD) {
            bestD = d;
            best = i;
        }
    }
    return best;
}

// The stop a press of `dir` ("up", "down", "left", "right") goes to from stop `from`: the one
// that way which is nearest, counting a step sideways off the line as three times as far, and
// one that overlaps this stop's row (or column) before any that doesn't. With nothing that way
// it stays. From no stop (-1) it is the first.
function step(list, from, dir) {
    if (list.length === 0)
        return -1;
    if (from < 0 || from >= list.length)
        return 0;
    var a = list[from];
    var ax = a.x + a.w / 2, ay = a.y + a.h / 2;
    var horizontal = dir === "left" || dir === "right";
    var sign = dir === "left" || dir === "up" ? -1 : 1;
    var best = from, bestScore = Infinity;
    for (var i = 0; i < list.length; i++) {
        if (i === from)
            continue;
        var b = list[i];
        var bx = b.x + b.w / 2, by = b.y + b.h / 2;
        var along = (horizontal ? bx - ax : by - ay) * sign;
        if (along <= 2)
            continue;
        var off = Math.abs(horizontal ? by - ay : bx - ax);
        var overlaps = horizontal
            ? b.y < a.y + a.h && a.y < b.y + b.h
            : b.x < a.x + a.w && a.x < b.x + b.w;
        var score = along + off * 3 + (overlaps ? 0 : 10000);
        if (score < bestScore) {
            bestScore = score;
            best = i;
        }
    }
    return best;
}

// Whether `item` is made clickable by a TapHandler of its own: handlers sit in an item's
// `resources`, not its children, and a TapHandler is the only one with both of these.
function tappable(item) {
    var res = item && item.resources ? item.resources : [];
    for (var i = 0; i < res.length; i++) {
        var h = res[i];
        if (h && h.gesturePolicy !== undefined && h.tapCount !== undefined && h.enabled !== false)
            return true;
    }
    return false;
}
