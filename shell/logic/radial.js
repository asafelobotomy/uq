.pragma library

// uqRadial's sums (shell/input/Radial.qml): which slot an angle points at, stepping round, where
// each slot sits, and the ring to show before uqpad has sent its own (crates/uqpad/src/radial.rs
// is where the ring and its items come from; FALLBACK is its default ring, for a session
// without uqpad).

var FALLBACK = [
    { id: "appmenu", kind: "shell", arg: "appmenu", label: "App menu", icon: "applications-all" },
    { id: "lookseedo", kind: "shell", arg: "lookseedo", label: "look=see>do_", icon: "system-search" },
    { id: "osk", kind: "shell", arg: "osk", label: "On-screen keyboard", icon: "input-keyboard" },
    { id: "screenshot", kind: "exec", arg: ["uq-screenshot", "print"], label: "Screenshot", icon: "applets-screenshooter" },
    { id: "notifications", kind: "shell", arg: "notif-centre", label: "Notifications", icon: "preferences-desktop-notification" },
    { id: "quicksettings", kind: "shell", arg: "quick-settings", label: "Quick settings", icon: "preferences-system" },
    { id: "powermenu", kind: "shell", arg: "power-menu", label: "Power menu", icon: "system-shutdown" },
    { id: "switcher", kind: "shell", arg: "switcher", label: "Switch windows", icon: "preferences-system-windows" }
];

var KINDS = ["shell", "exec", "window", "app", "cmd"];

// Items from uqpad, checked: anything malformed is left out.
function clean(items) {
    if (!Array.isArray(items))
        return [];
    return items.filter(function (it) {
        return it && typeof it === "object" && typeof it.id === "string"
            && KINDS.indexOf(it.kind) >= 0
            && (typeof it.arg === "string" || Array.isArray(it.arg));
    });
}

// The slot `angle` (degrees clockwise from the top) points at, slot 0 being at the top.
function indexAt(angle, count) {
    if (count <= 0)
        return -1;
    var slice = 360 / count;
    var a = ((Number(angle) % 360) + 360) % 360;
    return Math.round(a / slice) % count;
}

// The angle of slot i's centre.
function angleOf(i, count) {
    return count > 0 ? i * 360 / count : 0;
}

// One step round the ring; from no slot, next starts at the top and prev at the last.
function step(index, count, next) {
    if (count <= 0)
        return -1;
    if (index < 0)
        return next ? 0 : count - 1;
    return (index + (next ? 1 : count - 1)) % count;
}

// Slot i's centre, relative to the ring's centre, on a circle of radius r.
function slotXY(i, count, r) {
    var rad = angleOf(i, count) * Math.PI / 180;
    return { x: Math.round(Math.sin(rad) * r), y: Math.round(-Math.cos(rad) * r) };
}

// The angle from the ring's centre to a point (the pointer), and whether it is far enough out
// to mean a slot rather than the middle.
function pointAt(dx, dy, inner) {
    var d = Math.sqrt(dx * dx + dy * dy);
    var a = Math.atan2(dx, -dy) * 180 / Math.PI;
    return { angle: (a + 360) % 360, out: d >= inner };
}

// Digits 1-9 then 0 for the tenth: the slot a number key picks, or -1.
function indexOfDigit(text, count) {
    if (typeof text !== "string" || text.length !== 1 || text < "0" || text > "9")
        return -1;
    var n = text === "0" ? 9 : Number(text) - 1;
    return n < count ? n : -1;
}
