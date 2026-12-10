.pragma library
.import "dock.js" as Dock

// The right-click menu of an app in the app menu and look=see>do_: what it lists, in order, and
// what each row asks the bridge to do. Pure data in, data out; names stay plain for UqText.
//
//   Open
//   the app's own actions        (desktop entry [Desktop Action]s: "New Private Window")
//   actions other apps add       (uQ app actions, Phase 4 §2.4.2)
//   ─────
//   Add to favourites / Remove from favourites   (favourites are the apps pinned to the bar)
//   Uninstall…                   (only for a package or Flatpak that isn't part of uQ)

var MAX_DESKTOP_ACTIONS = 8;

function _list(v) {
    if (!v)
        return [];
    if (Array.isArray(v))
        return v;
    var out = [];
    for (var i = 0; i < (v.length || 0); i++)
        out.push(v[i]);
    return out;
}

// A desktop entry's actions as {id, name}, from Quickshell's DesktopEntry.actions: named ones
// with an id the bridge accepts, in the entry's order.
function desktopActions(list) {
    var out = [];
    _list(list).forEach(function (a) {
        if (!a || out.length >= MAX_DESKTOP_ACTIONS)
            return;
        var id = String(a.id || ""), name = String(a.name || "").trim();
        if (name !== "" && /^[A-Za-z0-9._-]{1,128}$/.test(id))
            out.push({ id: id, name: name });
    });
    return out;
}

function isFavourite(pinned, appId) {
    return _list(pinned).indexOf(appId) >= 0;
}

// rows(appId, desktop, integrations, pinned, loaded, owner) -> [{kind, text, ...}]
//   desktop:      desktopActions(); integrations: Widgets.actionsFor(appId) ({id, name});
//   pinned:       Settings.values.pinned; loaded: Settings.loaded;
//   owner:        the bridge's AppOwner reply, or null while it is on its way.
function rows(appId, desktop, integrations, pinned, loaded, owner) {
    var out = [{ kind: "open", text: "Open" }];
    _list(desktop).forEach(function (a) {
        out.push({ kind: "desktop", text: a.name, action: a.id });
    });
    _list(integrations).forEach(function (a) {
        if (a && typeof a.id === "string")
            out.push({ kind: "integration", text: String(a.name || a.id), action: a });
    });
    var more = [];
    var fav = isFavourite(pinned, appId);
    if (loaded && Dock.togglePin(_list(pinned).slice(), appId, true) !== null)
        more.push({ kind: "favourite", text: fav ? "Remove from favourites" : "Add to favourites", on: fav });
    if (owner && owner.removable === true)
        more.push({ kind: "uninstall", text: "Uninstall…", flatpak: owner.kind === "flatpak" || owner.kind === "container" });
    if (more.length > 0)
        out.push({ kind: "separator", text: "" });
    return out.concat(more);
}

// The pin list after the favourite row is chosen, or null when nothing should change.
function toggledFavourites(pinned, appId, loaded) {
    return Dock.togglePin(_list(pinned).slice(), appId, loaded);
}

// The bridge call a row makes, or null for rows the menu handles itself (favourite, separator,
// a Flatpak's first Uninstall… click, which asks first).
function call(row, appId) {
    if (!row || typeof appId !== "string" || appId === "")
        return null;
    switch (row.kind) {
    case "open":
        return { call: "Launch", args: [{ desktop_id: appId }] };
    case "desktop":
        return { call: "Launch", args: [{ desktop_id: appId, desktop_action: row.action }] };
    case "uninstall":
        return { call: "Uninstall", args: [appId] };
    }
    return null;
}

// What the confirm step says before a Flatpak is removed.
function confirmText(name) {
    var n = String(name || "").trim() || "this app";
    return "Uninstall " + n + "? Its settings and files stay.";
}

// The next row the keyboard lands on from `index` going `step` (+1/-1), skipping separators;
// wraps around. -1 when there is none.
function nextRow(list, index, step) {
    var rs = _list(list), n = rs.length;
    if (n === 0)
        return -1;
    var i = index;
    for (var k = 0; k < n; k++) {
        i = ((i + step) % n + n) % n;
        if (rs[i] && rs[i].kind !== "separator")
            return i;
    }
    return -1;
}
