.pragma library

// "Allow this device?" for USBGuard (services/UsbGuard.qml watches, privacy/UsbPrompt.qml asks).
// Bindle's usbguard module blocks devices plugged in after setup, except input-only ones, and
// lets wheel allow them. Input here is `usbguard watch` and `usbguard list-devices --blocked`
// output, which carries the device's own name: untrusted, so it is cleaned and capped.

// USB interface classes, as a person would say them. Others (hubs, vendor ones) say "device".
var CLASSES = {
    "01": "sound device",
    "02": "network adapter",
    "03": "keyboard or mouse",
    "06": "camera",
    "07": "printer",
    "08": "drive",
    "0a": "network adapter",
    "0b": "card reader",
    "0e": "camera",
    "10": "camera",
    "e0": "wireless adapter"
};

function clean(s, max) {
    return String(s || "").replace(/[\u0000-\u001f\u007f]/g, " ").replace(/\s+/g, " ").trim().slice(0, max);
}

// A device rule's parts: {id, name, classes: ["08", ...]}.
function parseRule(rule) {
    rule = String(rule || "");
    var id = /\bid ([0-9a-f*]{4}:[0-9a-f*]{4})/i.exec(rule);
    var name = /\bname "((?:[^"\\]|\\.)*)"/.exec(rule);
    var ifs = /\bwith-interface (?:\{([^}]*)\}|(\S+))/.exec(rule);
    var classes = [];
    if (ifs) {
        var list = (ifs[1] !== undefined ? ifs[1] : ifs[2]).trim().split(/\s+/);
        for (var i = 0; i < list.length; i++) {
            var c = list[i].slice(0, 2).toLowerCase();
            if (/^[0-9a-f]{2}$/.test(c) && classes.indexOf(c) < 0)
                classes.push(c);
        }
    }
    return {
        usbId: id ? id[1].toLowerCase() : "",
        name: name ? clean(name[1].replace(/\\(.)/g, "$1"), 80) : "",
        classes: classes
    };
}

// What the device says it is: "a drive and a keyboard or mouse".
function kinds(classes) {
    var out = [];
    for (var i = 0; i < (classes || []).length; i++) {
        var k = CLASSES[classes[i]];
        if (k && out.indexOf(k) < 0)
            out.push(k);
    }
    return out;
}

function describe(classes) {
    var k = kinds(classes);
    if (!k.length)
        return "a USB device";
    if (k.length === 1)
        return "a " + k[0];
    return "a " + k.slice(0, -1).join(", a ") + " and a " + k[k.length - 1];
}

// A keyboard that is also something else is how a BadUSB stick types commands.
function warns(classes) {
    var c = classes || [];
    if (c.indexOf("03") < 0)
        return false;
    for (var i = 0; i < c.length; i++)
        if (c[i] !== "03" && c[i] !== "09" && c[i] !== "01")
            return true;
    return false;
}

function device(id, rule) {
    var r = parseRule(rule);
    return {
        id: String(id),
        name: r.name !== "" ? r.name : (r.usbId !== "" ? "USB device " + r.usbId : "USB device"),
        what: describe(r.classes),
        warn: warns(r.classes)
    };
}

// `usbguard watch` reader. feed() takes one line and returns an event once a block is complete:
//   {op: "ask", device} for a device plugged in and blocked; {op: "gone", id} once it is
//   removed or allowed. Other blocks return null.
function watcher() {
    return { kind: "", id: "", fields: {} };
}

function feed(w, line) {
    line = String(line || "");
    var head = /^\[device\] (\w+): id=(\d+)/.exec(line);
    if (head) {
        w.kind = head[1];
        w.id = head[2];
        w.fields = {};
        return null;
    }
    var kv = /^ (\w+)=(.*)$/.exec(line);
    if (!kv || w.kind === "")
        return null;
    w.fields[kv[1]] = kv[2];
    var f = w.fields;
    if (w.kind === "PresenceChanged" && kv[1] === "device_rule") {
        w.kind = "";
        if (f.event === "Insert" && f.target === "block")
            return { op: "ask", device: device(w.id, f.device_rule) };
        if (f.event === "Remove")
            return { op: "gone", id: w.id };
        return null;
    }
    if (w.kind === "PolicyChanged" && kv[1] === "rule_id") {
        w.kind = "";
        return f.target_new === "allow" ? { op: "gone", id: w.id } : null;
    }
    return null;
}

// `usbguard list-devices --blocked`: "12: block id 1234:5678 serial ... name ...", one a line.
function parseBlocked(text) {
    var out = [];
    var lines = String(text || "").split("\n");
    for (var i = 0; i < lines.length; i++) {
        var m = /^(\d+): block (.*)$/.exec(lines[i]);
        if (m)
            out.push(device(m[1], "block " + m[2]));
    }
    return out;
}

// The queue, without repeats, oldest first.
function add(list, d) {
    for (var i = 0; i < list.length; i++)
        if (list[i].id === d.id)
            return list;
    return list.concat([d]);
}

function drop(list, id) {
    return list.filter(function (d) { return d.id !== String(id); });
}

// The command for an answer: "once" allows until it is unplugged, "always" adds a rule.
function command(answer, id) {
    if (!/^\d+$/.test(String(id)))
        return [];
    if (answer === "always")
        return ["usbguard", "allow-device", "-p", String(id)];
    if (answer === "once")
        return ["usbguard", "allow-device", String(id)];
    return [];
}
