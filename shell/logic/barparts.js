.pragma library

// The parts an island can show or leave out ("Show in the bar" in its settings), kept in
// shell.bar.options.<island> as one switch each, on unless set to false. Same keys as
// uq_core::settings::bar::{SystemOptions, StatusOptions, SysMonOptions}.
var PARTS = {
    system: [{ id: "workspaces", name: "Workspaces" }, { id: "dock", name: "Pinned apps" }],
    status: [{ id: "network", name: "Network" }, { id: "vpn", name: "VPN lock" },
             { id: "bluetooth", name: "Bluetooth" }, { id: "sound", name: "Sound" },
             { id: "battery", name: "Battery" }, { id: "media", name: "What is playing" }],
    sysmon: [{ id: "cpu", name: "Processor" }, { id: "mem", name: "Memory" },
             { id: "gpu", name: "Graphics card" }, { id: "temp", name: "Temperature" }]
};

// What always shows, said under the switches.
var ALWAYS = {
    system: "The app menu button always shows.",
    status: "The quick settings button always shows. An icon also needs something to show: the battery only on a laptop, Bluetooth only while it is on.",
    sysmon: "The island's popup shows every reading."
};

function partsOf(island) {
    return PARTS[island] || [];
}

// Whether part `id` shows, given the island's options.
function on(opts, id) {
    return !(opts && opts[id] === false);
}

// The island's options with part `id` turned on or off: every switch written out, anything else
// the island keeps there left as it is. Null for an island or part that doesn't exist.
function withPart(island, opts, id, value) {
    var parts = PARTS[island], known = false, out = {};
    if (!parts)
        return null;
    for (var k in opts)
        out[k] = opts[k];
    for (var i = 0; i < parts.length; i++) {
        out[parts[i].id] = on(opts, parts[i].id);
        if (parts[i].id === id)
            known = true;
    }
    if (!known)
        return null;
    out[id] = value === true;
    return out;
}

// The layouts to go back to (newest last, each as JSON of {layout, selected}: what
// SetBarLayout takes and the island that was chosen then) with one more added: not the same
// layout twice in a row, and at most `max` of them.
function pushUndo(stack, setting, max, selected) {
    var layout = JSON.stringify(setting);
    if (stack.length > 0 && JSON.stringify(JSON.parse(stack[stack.length - 1]).layout) === layout)
        return stack;
    var out = stack.concat([JSON.stringify({ layout: setting, selected: selected || "" })]);
    return out.length > max ? out.slice(out.length - max) : out;
}

// The newest entry of `stack` as {layout, selected}, or null when there is none.
function lastUndo(stack) {
    return stack.length > 0 ? JSON.parse(stack[stack.length - 1]) : null;
}
