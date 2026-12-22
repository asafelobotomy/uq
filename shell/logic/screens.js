.pragma library

// The brightness of desktop monitors (shell/brightness/Monitors.qml). Pure: what
// `uqctl brightness screens` said, which screens a key or a slider changes, and the fixed argv.

var LIST = ["uqctl", "brightness", "screens"];

// The monitors that are on in Settings › Displays and answered, as
// `[{id, label, output, bus, percent}]`. Anything else in the reply is dropped.
function parse(text) {
    var v;
    try {
        v = JSON.parse(text);
    } catch (e) {
        return [];
    }
    var all = v && Array.isArray(v.screens) ? v.screens : [];
    return all.filter(function (s) {
        return s && s.on === true && typeof s.id === "string" && s.id !== ""
            && Number.isInteger(s.bus) && Number.isInteger(s.percent);
    }).map(function (s) {
        return { id: s.id, label: String(s.label || s.id), output: String(s.output || ""), bus: s.bus,
            percent: clamp(s.percent) };
    });
}

function clamp(p) {
    return Math.max(0, Math.min(100, Math.round(p)));
}

function setArgs(screen, percent) {
    return ["uqctl", "brightness", clamp(percent) + "%", "--screen", screen.id, "--bus", String(screen.bus)];
}

// The list with `id` at `percent`.
function withPercent(list, id, percent) {
    return list.map(function (s) {
        return s.id === id ? Object.assign({}, s, { percent: clamp(percent) }) : s;
    });
}

// What a brightness key changes: `{panel, ids}`, the laptop's own panel and which monitors.
// Linked, everything; otherwise the screen being worked on (`focused`, its connector), and the
// panel when that one can't be changed.
function keyTargets(list, linked, hasPanel, focused) {
    var all = list.map(function (s) { return s.id; });
    if (linked)
        return { panel: hasPanel, ids: all };
    var here = list.filter(function (s) { return s.output !== "" && s.output === focused; });
    if (here.length > 0)
        return { panel: false, ids: [here[0].id] };
    return hasPanel ? { panel: true, ids: [] } : { panel: false, ids: all };
}

// The one level a linked slider shows: the panel's, else the first monitor's.
function together(list, hasPanel, panelPercent) {
    return hasPanel ? panelPercent : list.length > 0 ? list[0].percent : 0;
}
