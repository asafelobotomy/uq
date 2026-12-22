pragma Singleton
import QtQuick
import "../logic/backoff.js" as Backoff
import "../logic/sharing.js" as Sharing

// Protocol side of the `uqctl bridge` link. Pure QML (testable under qmltestrunner); the
// Process lives in BridgeIo.qml, which feeds lines in and reports start/exit.
QtObject {
    id: root

    // --- public state ---
    property bool connected: false      // true after Hello
    property bool uqdUp: false
    property bool locked: false
    property bool sharing: false        // screen sharing (Hyprland screencast), spec §2.10
    property var weather: null          // last Weather event data; null until one arrives / cleared
    property var publicIp: null
    // The data islands' last events (shell.bar): null until one arrives, or once the island
    // is taken off the bar.
    property var stocks: null
    property var news: null
    // The subscribed calendars' events (logic/calendar.js); null without any.
    property var calendar: null
    // Counts and progress apps report for their tabs (logic/badges.js), by desktop id.
    property var badges: ({})
    property var sysmon: null
    property var worldClock: null
    // Owner of org.freedesktop.Notifications (spec 2.3); known stays false until a NotifOwner event.
    property var notifOwner: ({ known: false, owner: null, name: "", self: false })
    property string configError: ""
    // Widgets and app actions from other apps, as the bridge last sent them (Phase 4 §2.2,
    // §2.4.2); shell/widgets/Widgets.qml cleans them up. Kept across bridge restarts: the new
    // bridge sends both again at once.
    property var widgets: []
    property var appActions: []

    signal event(string name, var data)
    signal themeChanged()
    signal settingsChanged(var settings)
    signal layoutChanged(string ws, string layout)
    // The active profile's id, or "" (also sent when the list of profiles changes).
    signal profileChanged(string id)
    // A window pick began (uqd's PickRequested): show the overlay and answer with PickDone.
    signal pickRequested(string token)
    // look=see>do_ results: {generation, provider, provider_name, source_dir, items}.
    signal searchResults(var data)
    // logind PrepareForSleep (true before sleep, false on resume) and the session's Lock signal.
    signal prepareForSleep(bool sleeping)
    signal lockRequested()

    // --- transport, set by BridgeIo ---
    property var writer: null           // function(line)
    // The Process should be running while this is true.
    property bool processWanted: true

    // --- restart/backoff ---
    property int attempt: 0
    property int restartDelay: 0
    property int stableMs: 60000
    property int nextId: 1
    // Null-prototype map: a plain {} would treat inherited names (toString, …) as pending ids.
    property var pending: Object.create(null)
    // The bridge answers "busy" while its request slots are full: logged once until a call
    // gets through again.
    property bool busy: false

    function reset() {
        restartTimer.stop();
        stableTimer.stop();
        attempt = 0;
        restartDelay = 0;
        processWanted = true;
        connected = false;
        uqdUp = false;
        locked = false;
        shares = Sharing.start();
        sharing = false;
        weather = null;
        publicIp = null;
        stocks = null;
        news = null;
        calendar = null;
        badges = ({});
        sysmon = null;
        worldClock = null;
        notifOwner = ({ known: false, owner: null, name: "", self: false });
        configError = "";
        busy = false;
        failPending("reset");
    }

    function processStarted() {
        processWanted = true;
        stableTimer.interval = stableMs;
        stableTimer.restart();
    }

    function processExited() {
        // BridgeIo reports both `exited` and a failed start (runningChanged only); count once.
        if (!processWanted)
            return;
        stableTimer.stop();
        connected = false;
        uqdUp = false;
        writer = null;
        failPending("bridge exited");
        restartDelay = Backoff.next(attempt);
        attempt++;
        processWanted = false;
        restartTimer.interval = restartDelay;
        restartTimer.restart();
    }

    function failPending(msg) {
        var p = pending;
        pending = Object.create(null);
        for (var id in p)
            p[id]._reject(msg);
    }

    function makeCall() {
        var ok = [], bad = [];
        var settled = false, value, failed = false;
        var h = {
            then: function (cb) {
                if (settled && !failed) cb(value); else if (!settled) ok.push(cb);
                return h;
            },
            catch: function (cb) {
                if (settled && failed) cb(value); else if (!settled) bad.push(cb);
                return h;
            },
            _resolve: function (v) {
                if (settled) return;
                settled = true; value = v;
                ok.forEach(function (cb) { cb(v); });
            },
            _reject: function (e) {
                if (settled) return;
                settled = true; failed = true; value = e;
                bad.forEach(function (cb) { cb(e); });
            }
        };
        return h;
    }

    // Promise-like: returns {then(cb), catch(cb)}.
    function call(name, args) {
        var h = makeCall();
        if (!writer) {
            // Not attached: fail on the next turn so callers can attach handlers first.
            Qt.callLater(function () { h._reject("bridge not running"); });
            return h;
        }
        var id = nextId++;
        var p = pending;
        p[id] = h;
        pending = p;
        writer(JSON.stringify({ v: 1, id: id, call: name, args: args || [] }));
        return h;
    }

    function feed(line) {
        var m;
        try { m = JSON.parse(line); } catch (e) { return; }
        if (m === null || typeof m !== "object" || m.v !== 1)
            return;
        if (typeof m.event === "string") {
            handleEvent(m.event, m.data === undefined ? null : m.data);
        } else if (m.id !== undefined && Object.prototype.hasOwnProperty.call(pending, m.id)) {
            var h = pending[m.id];
            var p = pending;
            delete p[m.id];
            pending = p;
            var err = m.err === undefined ? undefined : String(m.err);
            if (err === "busy" && !busy)
                console.warn("uq[SHELL-003] bridge busy: refusing calls until one finishes");
            busy = err === "busy";
            if (err !== undefined)
                h._reject(err);
            else
                h._resolve(m.ok === undefined ? null : m.ok);
        }
    }

    function handleEvent(name, data) {
        switch (name) {
        case "Hello":
            uqdUp = !!(data && data.uqd_up);
            locked = !!(data && data.locked);   // initial value; LockState events follow
            connected = true;
            break;
        case "LockState":
            if (data && typeof data === "object" && typeof data.locked === "boolean")
                locked = data.locked;
            break;
        case "PrepareForSleep":
            if (data && typeof data === "object" && typeof data.sleeping === "boolean")
                prepareForSleep(data.sleeping);
            break;
        case "LockRequested": lockRequested(); break;
        case "UqdUp": uqdUp = true; break;
        case "UqdDown": uqdUp = false; break;
        case "ThemeChanged": themeChanged(); break;
        case "SettingsChanged": settingsChanged(data); break;
        case "LayoutChanged":
            // The selector uqd stored: "2", "name:web" or "special:x" (GetLayouts' keys).
            if (data) layoutChanged(String(data.workspace), String(data.layout));
            break;
        case "ProfileChanged": if (data) profileChanged(String(data.id)); break;
        case "PickRequested": if (data) pickRequested(String(data.token)); break;
        case "Weather": weather = data; break;
        case "PublicIp": publicIp = data; break;
        case "Stocks": stocks = data && typeof data === "object" ? data : null; break;
        case "Calendar": calendar = data && typeof data === "object" ? data : null; break;
        case "Badges": badges = data && typeof data === "object" ? data : ({}); break;
        case "News": news = data && typeof data === "object" ? data : null; break;
        case "SysMon": sysmon = data && typeof data === "object" ? data : null; break;
        case "WorldClock": worldClock = Array.isArray(data) ? data : null; break;
        case "NotifOwner":
            if (data && typeof data === "object")
                notifOwner = {
                    known: true,
                    owner: data.owner === null || data.owner === undefined ? null : String(data.owner),
                    name: data.name ? String(data.name) : "",
                    self: data.self === true
                };
            break;
        case "SearchResults":
            if (data && typeof data === "object") searchResults(data);
            break;
        case "ConfigError": configError = data ? String(data.message) : ""; break;
        case "Widgets": widgets = Array.isArray(data) ? data : []; break;
        case "AppActions": appActions = Array.isArray(data) ? data : []; break;
        }
        event(name, data);
    }

    property var shares: Sharing.start()
    function handleRawEvent(name, data) {
        if (name !== "screencastv2")
            return;
        shares = Sharing.event(shares, data, Date.now());
        sharing = Sharing.sharing(shares);
    }
    // OwnShot: uQ takes a picture of the window called `title`, or is done with it.
    function ownPicture(title, taking) {
        shares = Sharing.claim(shares, title, taking, Date.now());
    }

    property Timer restartTimer: Timer {
        onTriggered: root.processWanted = true
    }
    // Resets the backoff once a connection has stayed up for stableMs.
    property Timer stableTimer: Timer {
        onTriggered: root.attempt = 0
    }
}
