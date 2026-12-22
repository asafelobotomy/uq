pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../core"
import "../logic/net.js" as Net
import "../logic/vpnretry.js" as Retry

// The VPN the status island shows: NetworkManager's active VPN connection (nmcli) or Tailscale's
// exit node. One copy for every screen's bar, so the tools run once rather than once per screen,
// and the bridge hears NetworkChanged once per change.
//
// NetworkManager is followed by `nmcli monitor`, which prints a line on every change; the active
// connections are read again after one. Only while the monitor can't run is nmcli polled.
// Tailscale has no such stream, but an exit node going on or off changes the routes through
// tailscale0, which `ip monitor route` prints: `tailscale status` is read after one, after any
// NetworkManager change and once a minute (every 10 s while the route monitor can't run and
// tailscaled answers). A missing tool
// is tried again after 5 minutes. An error answer keeps the last VPN for a short grace with a
// couple of quick retries (Retry), then clears it.
Singleton {
    id: root

    readonly property int pollMs: 10000
    readonly property int idleMs: 60000
    readonly property int retryMs: 300000

    property var vpnConn: null          // string | null, from nmcli
    property var exitNode: null         // string | null, from tailscale
    // The status island's VPN dropdown: Net.parseNmcliConnection() of the active VPN (read when
    // it changes and when the dropdown opens), and Net.parseTailscale() of the last status.
    property var nmDetails: null
    property var tsDetails: null
    // uQbit's torrent kill switch (`uqbit status --json`'s vpn), or null without uQbit.
    property var torrentVpn: null
    // oysterAV's leak checks for the VPN (Net.parseLeaks), or null without oysterAV or a VPN.
    property var vpnLeaks: null
    readonly property bool vpnActive: Net.vpnActive(vpnConn, exitNode)
    readonly property string vpnLabel: vpnConn ? String(vpnConn) : (exitNode ? String(exitNode) : "")

    property double nmFailedAt: 0
    property double tsFailedAt: 0
    // When tailscale last answered with an error (tailscaled not running): polled slower then.
    property double tsDownAt: 0
    property var nmStreak: Retry.ok()
    property var tsStreak: Retry.ok()
    property double tsLastRun: 0
    property var lastSent: null         // identity string last sent, null = nothing sent
    readonly property string vpnId: Net.vpnIdentity(vpnConn, exitNode)

    function pollNetwork(force) {
        var now = Date.now();
        if ((force || !root.nmMonitor.running) && !root.nm.running && Net.retryDue(nmFailedAt, now, retryMs))
            root.nm.running = true;
        var due = force || (!tsDownAt && !root.routeMonitor.running) || now - tsLastRun >= idleMs - 500;
        if (due && !root.ts.running && Net.retryDue(tsFailedAt, now, retryMs)) {
            tsLastRun = now;
            root.ts.running = true;
        }
    }
    function sendVpn() {
        var id = vpnId;
        if (!Net.identityChanged(lastSent, id))
            return;
        lastSent = id;
        Bridge.call("NetworkChanged", [{ vpn_active: vpnActive }]).catch(function () {});
    }
    onVpnIdChanged: settle.restart()
    onVpnConnChanged: refreshDetails()

    // Read the active NetworkManager VPN's details again (the dropdown calls this as it opens).
    function refreshDetails() {
        if (!root.uqbit.running)
            root.uqbit.running = true;
        if (!root.leaks.running)
            root.leaks.running = true;
        if (!vpnConn) {
            nmDetails = null;
            return;
        }
        if (root.nmDetail.running) {
            root.nmDetail.again = true;
        } else {
            root.nmDetail.name = String(vpnConn);
            root.nmDetail.running = true;
        }
    }

    Component.onCompleted: {
        pollNetwork(true);
        settle.restart();      // once at startup with the current value
    }

    property Timer pollTimer: Timer {
        interval: root.pollMs
        running: true
        repeat: true
        onTriggered: root.pollNetwork(false)
    }
    property Timer settle: Timer {
        interval: 3000
        onTriggered: root.sendVpn()
    }
    // A burst of monitor lines (a connection coming up prints several) is one look.
    property Timer changed: Timer {
        interval: 500
        onTriggered: root.pollNetwork(true)
    }
    property Connections bridge: Connections {
        target: Bridge
        function onConnectedChanged() {
            if (Bridge.connected) {
                root.lastSent = null;
                root.settle.restart();
            }
        }
    }

    // `nmcli monitor`: a line per NetworkManager change. If it can't start or ends, nmcli is
    // polled instead (and the monitor tried again with the retry).
    property double monFailedAt: 0
    property Process nmMonitor: Process {
        // Ends with the shell (setpriv --pdeathsig; see BridgeIo.qml). A missing nmcli is
        // setpriv exiting 127: running still goes false, so the retry below is unchanged.
        command: ["/usr/bin/setpriv", "--pdeathsig", "TERM", "--", "nmcli", "monitor"]
        running: Net.retryDue(root.monFailedAt, Date.now(), root.retryMs)
        stdout: SplitParser {
            onRead: root.changed.restart()
        }
        onRunningChanged: {
            if (!running) {
                root.monFailedAt = Date.now();
                root.monRetry.restart();
            }
        }
    }
    property Timer monRetry: Timer {
        interval: root.retryMs
        onTriggered: root.monFailedAt = 0
    }

    // `ip monitor route`: a line per route change, those of Tailscale's own table included.
    property double routeFailedAt: 0
    property Process routeMonitor: Process {
        command: ["/usr/bin/setpriv", "--pdeathsig", "TERM", "--", "ip", "monitor", "route"]
        running: Net.retryDue(root.routeFailedAt, Date.now(), root.retryMs)
        stdout: SplitParser {
            onRead: function (line) {
                if (Net.tailscaleRoute(line))
                    root.changed.restart();
            }
        }
        onRunningChanged: {
            if (!running) {
                root.routeFailedAt = Date.now();
                root.routeRetry.restart();
            }
        }
    }
    property Timer routeRetry: Timer {
        interval: root.retryMs
        onTriggered: root.routeFailedAt = 0
    }

    // A failed start (missing tool) emits runningChanged(false) without started(); a non-zero
    // exit is an ordinary result. Only the failed start is cached for 5 minutes by pollNetwork().
    // A non-zero exit is handled by Retry: a brief nmcli failure doesn't send vpn_active=false.
    property Timer nmGrace: Timer {
        interval: 500
        onTriggered: {
            if (nm.gotExit && !nm.gotOut) {
                nm.gotOut = true;
                nm.conclude();
            }
        }
    }
    property Timer nmQuickRetry: Timer {
        interval: Retry.QUICK_MS
        onTriggered: {
            if (!root.nm.running)
                root.nm.running = true;
        }
    }
    property Process nm: Process {
        id: nm
        property bool didStart: false
        property bool gotExit: false
        property bool gotOut: false
        property int exitCode: 0
        property string outText: ""
        // Exit code and stdout arrive in either order; decide once both are in (or grace after exit).
        function conclude() {
            if (!gotExit || !gotOut)
                return;
            gotExit = false;
            gotOut = false;
            root.nmGrace.stop();
            var res = Net.finishRun(exitCode, outText);
            root.nmFailedAt = 0;
            if (res.ok) {
                root.nmStreak = Retry.ok();
                root.nmQuickRetry.stop();
                root.vpnConn = Net.vpnName(Net.parseNmcliActive(res.text));
                return;
            }
            var r = Retry.failed(root.nmStreak, Date.now(), !!root.vpnConn);
            root.nmStreak = r.streak;
            if (r.clear)
                root.vpnConn = null;
            if (r.retry)
                root.nmQuickRetry.restart();
        }
        command: ["nmcli", "-t", "-f", "NAME,TYPE", "con", "show", "--active"]
        stdout: StdioCollector {
            onStreamFinished: {
                nm.outText = text;
                nm.gotOut = true;
                nm.conclude();
            }
        }
        onStarted: { didStart = true; gotExit = false; gotOut = false; outText = ""; }
        onExited: function (code) {
            exitCode = code;
            gotExit = true;
            var waiting = !gotOut;
            conclude();
            if (waiting)
                root.nmGrace.restart();
        }
        onRunningChanged: {
            if (running)
                return;
            if (Net.failedStart(didStart)) {
                root.nmFailedAt = Date.now();
                root.vpnConn = null;
            }
            didStart = false;
        }
    }
    property Timer tsGrace: Timer {
        interval: 500
        onTriggered: {
            if (ts.gotExit && !ts.gotOut) {
                ts.gotOut = true;
                ts.conclude();
            }
        }
    }
    property Timer tsQuickRetry: Timer {
        interval: Retry.QUICK_MS
        onTriggered: {
            if (!root.ts.running && Net.retryDue(root.tsFailedAt, Date.now(), root.retryMs))
                root.ts.running = true;
        }
    }
    property Process ts: Process {
        id: ts
        property bool didStart: false
        property bool gotExit: false
        property bool gotOut: false
        property int exitCode: 0
        property string outText: ""
        function conclude() {
            if (!gotExit || !gotOut)
                return;
            gotExit = false;
            gotOut = false;
            root.tsGrace.stop();
            var res = Net.finishRun(exitCode, outText);
            root.tsFailedAt = 0;
            if (res.ok) {
                root.tsDownAt = 0;
                root.tsStreak = Retry.ok();
                root.tsQuickRetry.stop();
                var parsed = Net.parseTailscale(res.text);
                root.exitNode = parsed ? parsed.exitNode : null;
                root.tsDetails = parsed && parsed.exitNode ? parsed : null;
                return;
            }
            // Polled once a minute (tsDownAt) after the quick retries.
            root.tsDownAt = Date.now();
            var r = Retry.failed(root.tsStreak, Date.now(), !!root.exitNode);
            root.tsStreak = r.streak;
            if (r.clear) {
                root.exitNode = null;
                root.tsDetails = null;
            }
            if (r.retry)
                root.tsQuickRetry.restart();
        }
        command: ["tailscale", "status", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                ts.outText = text;
                ts.gotOut = true;
                ts.conclude();
            }
        }
        onStarted: { didStart = true; gotExit = false; gotOut = false; outText = ""; }
        onExited: function (code) {
            exitCode = code;
            gotExit = true;
            var waiting = !gotOut;
            conclude();
            if (waiting)
                root.tsGrace.restart();
        }
        onRunningChanged: {
            if (running)
                return;
            if (Net.failedStart(didStart)) {
                root.tsFailedAt = Date.now();
                root.exitNode = null;
                root.tsDetails = null;
            }
            didStart = false;
        }
    }

    // `nmcli -t connection show id <name>`: the active VPN's type, server, interface and address.
    // The name is one argument (no shell); secrets stay hidden (no --show-secrets).
    property Process nmDetail: Process {
        id: nmDetail
        property bool again: false
        property string name: ""
        command: ["nmcli", "-t", "connection", "show", "id", name]
        stdout: StdioCollector {
            onStreamFinished: {
                if (nmDetail.name === String(root.vpnConn))
                    root.nmDetails = Net.parseNmcliConnection(text);
            }
        }
        onRunningChanged: {
            if (running)
                return;
            if (again) {
                again = false;
                root.refreshDetails();
            }
        }
    }

    // uQbit binds its torrents to the VPN; the dropdown says so. A missing uqbit is no line.
    property Process uqbit: Process {
        id: uqbit
        command: ["uqbit", "status", "--json"]
        stdout: StdioCollector {
            onStreamFinished: root.torrentVpn = Net.parseUqbit(text)
        }
        onRunningChanged: {
            if (!running && !didStart)
                root.torrentVpn = null;
            if (!running)
                didStart = false;
        }
        property bool didStart: false
        onStarted: didStart = true
    }

    // oysterAV checks whether IPv6, DNS or a rogue router's routes get around the VPN. Only run as
    // the dropdown opens or the VPN changes; a missing oyst-cli is no line.
    property Process leaks: Process {
        id: leaks
        command: ["oyst-cli", "status", "leaks", "--json"]
        stdout: StdioCollector {
            onStreamFinished: root.vpnLeaks = Net.parseLeaks(text)
        }
        onRunningChanged: {
            if (!running && !didStart)
                root.vpnLeaks = null;
            if (!running)
                didStart = false;
        }
        property bool didStart: false
        onStarted: didStart = true
    }
}
