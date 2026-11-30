.pragma library

// Tray icons uQ already shows elsewhere in the bar, by StatusNotifierItem id. Pure: the bar
// passes the ids and what is in use, this decides.
//
//   nm-applet         uQ's own network indicator sits beside the tray, so nm-applet's icon was a
//                     second Wi-Fi icon. nm-applet keeps running: it answers NetworkManager's
//                     password prompts (VPNs, enterprise Wi-Fi), which uQ doesn't.
//   org.notify.Panel  noti-fi's icon. While noti-fi is the notification backend it takes the
//                     bell's place in the Notifications island instead of sitting in the tray.
var NM_APPLET = "nm-applet";
var NOTIFI = "org.notify.Panel";
var OYSTERAV = "io.github.asafelobotomy.OysterAV";

// Whether the tray leaves out the item with this id. ctx: { notifiBell: noti-fi's icon is the bell,
// securityIcon: the bar has a Security island, which carries oysterAV's icon }.
function hiddenInTray(id, ctx) {
    if (id === NM_APPLET)
        return true;
    if (ctx === null || ctx === undefined)
        return false;
    return (id === NOTIFI && ctx.notifiBell === true) || (id === OYSTERAV && ctx.securityIcon === true);
}

// The item with this id among the tray's items (any array-like with .length), or null.
function find(items, id) {
    if (!items)
        return null;
    for (var i = 0; i < items.length; i++) {
        var it = items[i];
        if (it && it.id === id)
            return it;
    }
    return null;
}

// Whether the Notifications island shows noti-fi's tray icon in place of the bell: only while
// noti-fi is the backend and its icon is in the tray.
function notifiBell(backend, notifiItem) {
    return backend === "notifi" && notifiItem !== null && notifiItem !== undefined;
}

// The tray items to show, in order: not Passive (an app saying it has nothing to show) and not
// one uQ shows elsewhere (hiddenInTray). `items` is any array-like; ctx as hiddenInTray's.
function shownItems(items, ctx) {
    var out = [];
    for (var i = 0; items && i < items.length; i++) {
        var it = items[i];
        if (it && it.status !== PASSIVE && !hiddenInTray(it.id, ctx))
            out.push(it);
    }
    return out;
}

// Quickshell's Status.Passive, so this file needs no Quickshell import.
var PASSIVE = 0;

// How `count` icons fit in `room` pixels, each `cell` wide with `gap` between: {shown, more},
// where `more` is how many go in the "more" list. When they don't all fit, one cell is kept for
// the button that opens it.
function fit(count, room, cell, gap) {
    var n = Math.max(0, Math.floor((room + gap) / (cell + gap)));
    if (count <= n)
        return { shown: count, more: 0 };
    var shown = Math.max(0, n - 1);
    return { shown: shown, more: count - shown };
}

// --- an app's tray menu, as uQ draws it (bar/islands/TrayMenu.qml) ---

// A menu label for display: the access-key marker goes ("&Open" and "_Open" are "Open"; a
// doubled "&&" or "__" is one literal character), tabs and line breaks become spaces, and it is
// cut to 80 characters. An underscore between letters or digits ("my_file") is kept: it is part
// of a name, not a marker. Untrusted text in, plain text out (for UqText).
function menuLabel(text) {
    if (typeof text !== "string")
        return "";
    var s = text.replace(/[\t\r\n]+/g, " ");
    s = s.replace(/&(.)/g, "$1");
    s = s.replace(/__/g, "\u0000").replace(/(^|[^A-Za-z0-9])_(?=\S)/g, "$1").replace(/\u0000/g, "_");
    s = s.trim();
    return s.length > 80 ? s.substring(0, 79) + "…" : s;
}

// The sign before a row: "✓" for a ticked check box, "●" for the chosen radio button, else "".
// buttonType is QsMenuButtonType (0 none, 1 check box, 2 radio button); checkState is
// Qt.CheckState (2 = checked).
function menuMark(buttonType, checkState) {
    if (checkState !== 2)
        return "";
    return buttonType === 1 ? "✓" : (buttonType === 2 ? "●" : "");
}

// Whether any row of a menu can carry a sign, so the rows keep a column for it.
function menuHasMarks(entries) {
    if (!entries)
        return false;
    for (var i = 0; i < entries.length; i++)
        if (entries[i] && !entries[i].isSeparator && entries[i].buttonType > 0)
            return true;
    return false;
}
