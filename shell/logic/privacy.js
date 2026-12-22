.pragma library

// The privacy indicator's pure rules (services/PrivacyUse.qml gathers, the Status island shows).
// Inputs are plain objects so the tests need no PipeWire:
//   node: {name, type (PwNodeType flags as a number), properties ({} until bound)}
//   flags: {audio, audioIn, videoIn}: PwNodeType's Audio and AudioInStream bits, and the
//   matching video-in bits (Quickshell has no VideoInStream name), see services/PrivacyUse.qml
//   camera users: uqd's $XDG_RUNTIME_DIR/uq-camera.json, [{pid, app}]

// Programs that hold a camera or a stream for another app (its own stream names that app).
var BROKERS = ["pipewire", "wireplumber", "pipewire-media-session"];
// uQ's own processes: the shell's level meters and the like are not someone listening.
var OWN = ["quickshell", "qs", "uq-settings", "uqd"];

function props(n) {
    return n && n.properties && typeof n.properties === "object" ? n.properties : {};
}

// What a person calls the app behind a stream.
function appName(n) {
    var p = props(n);
    var name = p["application.name"] || p["application.process.binary"] || (n && n.name) || "";
    return String(name).slice(0, 60);
}

function own(n) {
    // Clear voice's filter listens only for the app that is recording, which is listed itself.
    if (String(n && n.name || "").indexOf("uq_clear_voice") === 0)
        return true;
    var bin = String(props(n)["application.process.binary"] || "");
    return OWN.indexOf(bin) >= 0;
}

function unique(list) {
    var out = [];
    for (var i = 0; i < list.length; i++)
        if (list[i] && out.indexOf(list[i]) < 0)
            out.push(list[i]);
    return out;
}

// Apps recording sound: capture streams (a stream that takes audio in), not peak monitors
// (pavucontrol's meters) and not uQ's own. A recording stream is PwNodeType.AudioInStream;
// its isSink is false (live PipeWire check), so the type is what tells.
function captureStreams(nodes, flags) {
    var out = [];
    for (var i = 0; i < (nodes || []).length; i++) {
        var n = nodes[i];
        if (n && Number(n.type) === flags.audioIn)
            out.push(n);
    }
    return out;
}

function micApps(streams) {
    var names = [];
    for (var i = 0; i < (streams || []).length; i++) {
        var n = streams[i];
        var p = props(n);
        if (p["stream.monitor"] === "true" || p["stream.monitor"] === true || own(n))
            continue;
        names.push(appName(n));
    }
    return unique(names);
}

// Streams taking video in: a camera read through PipeWire, or a screen share's viewer.
function videoStreams(nodes, flags) {
    var out = [];
    for (var i = 0; i < (nodes || []).length; i++) {
        var n = nodes[i];
        var t = Number(n && n.type);
        if (n && (t & flags.videoIn) === flags.videoIn && !(t & flags.audio) && !own(n))
            out.push(n);
    }
    return out;
}

// xdg-desktop-portal-hyprland makes one node per screen being shared.
function screenShares(nodes) {
    var count = 0;
    for (var i = 0; i < (nodes || []).length; i++)
        if (nodes[i] && /^xdph-streaming/.test(String(nodes[i].name || "")))
            count++;
    return count;
}

// uqd's camera file: a list of {pid, app}, or [] for anything else.
function parseCamera(text) {
    try {
        var v = JSON.parse(text);
        if (!Array.isArray(v))
            return [];
        return v.filter(function (u) { return u && typeof u.app === "string"; });
    } catch (e) {
        return [];
    }
}

// The apps using a camera: those holding one themselves; when only PipeWire holds it, the
// apps reading video through PipeWire that aren't watching a shared screen.
function cameraApps(users, videoApps, sharing) {
    var direct = [];
    var broker = false;
    for (var i = 0; i < (users || []).length; i++) {
        var app = String(users[i].app).slice(0, 60);
        if (BROKERS.indexOf(app) >= 0)
            broker = true;
        else if (OWN.indexOf(app) < 0)
            direct.push(app);
    }
    if (broker && !direct.length)
        direct = (videoApps || []).length ? videoApps.slice() : ["An app"];
    else if (broker && !sharing)
        direct = direct.concat(videoApps || []);
    return unique(direct);
}

// The indicator's rows: [{kind, label, apps}], microphone first. Empty when nothing is in use.
function rows(mic, camera, screens) {
    var out = [];
    if (mic.length)
        out.push({ kind: "mic", label: "Microphone", apps: mic });
    if (camera.length)
        out.push({ kind: "camera", label: "Camera", apps: camera });
    if (screens > 0)
        out.push({ kind: "screen", label: screens > 1 ? screens + " screens shared" : "Screen shared", apps: [] });
    return out;
}

// What a screen reader (and the tooltip) says: "In use: Microphone (Firefox), Camera (zoom)".
function spoken(list) {
    if (!list.length)
        return "";
    return "In use: " + list.map(function (r) {
        return r.apps.length ? r.label + " (" + r.apps.join(", ") + ")" : r.label;
    }).join(", ");
}
