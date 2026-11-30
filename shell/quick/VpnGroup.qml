pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../core"
import "../services"
import "../logic/net.js" as Net

// Quick settings and the network dropdown: the saved VPN and WireGuard connections
// (NetworkManager's), each with a switch. Hidden while there are none, or without nmcli. The list
// is read when the panel opens and after a switch or a VPN change; a switch runs
// `nmcli connection up|down id <name>` with the name as one argument. A VPN that needs a password
// uQ can't ask for says so and points at Settings. Names are untrusted: UqText only.
ColumnLayout {
    id: root

    // Set by the owner: the panel is open.
    property bool active: false
    // [{name, wireguard, active}] (net.js parseNmcliVpns).
    property var conns: []
    // The name being switched now, or "".
    property string busy: ""
    property string report: ""

    visible: conns.length > 0
    spacing: Theme.gapIn * 2

    function refresh() {
        // No nmcli (VpnStatus found none): nothing to list, and no failed start per open.
        if (VpnStatus.nmFailedAt !== 0)
            return;
        if (list.running)
            list.again = true;
        else
            list.running = true;
    }
    function toggle(conn) {
        var args = Net.vpnSwitchArgs(conn.name, !conn.active);
        if (busy !== "" || args === null)
            return;
        busy = conn.name;
        report = "";
        sw.turningOn = !conn.active;
        sw.command = args;
        sw.running = true;
    }

    onActiveChanged: {
        if (active)
            refresh();
        else
            report = "";
    }
    Component.onCompleted: if (active) refresh()

    Connections {
        target: VpnStatus
        function onVpnConnChanged() { if (root.active) root.refresh(); }
    }

    Process {
        id: list
        property bool again: false
        command: ["nmcli", "-t", "-f", "NAME,TYPE,ACTIVE", "connection", "show"]
        stdout: StdioCollector {
            onStreamFinished: root.conns = Net.parseNmcliVpns(text)
        }
        onRunningChanged: {
            if (!running && again) {
                again = false;
                root.refresh();
            }
        }
    }
    Process {
        id: sw
        property bool turningOn: false
        onExited: function (code) {
            if (code !== 0) {
                console.warn("uq[QUICK-001] VPN " + (turningOn ? "up" : "down") + " failed: nmcli exit " + code);
                root.report = turningOn
                    ? "Couldn't connect. If this VPN asks for a password, connect it in Settings › Network."
                    : "Couldn't disconnect the VPN.";
            }
            root.busy = "";
            root.refresh();
            // The bar's lock follows at once, without waiting for `nmcli monitor`.
            VpnStatus.pollNetwork(true);
        }
    }

    UqText {
        text: "VPN"
        color: Theme.textMuted
        font.bold: true
    }

    Repeater {
        model: root.conns
        delegate: ToggleRow {
            required property var modelData
            objectName: "vpnRow"
            glyph: "🔒"
            label: modelData.name + (root.busy === modelData.name
                ? (modelData.active ? " · Disconnecting…" : " · Connecting…") : "")
            on: modelData.active
            enabled: root.busy === ""
            opacity: enabled || root.busy === modelData.name ? 1 : 0.5
            onToggled: root.toggle(modelData)
        }
    }

    UqText {
        objectName: "vpnReport"
        visible: root.report !== ""
        Layout.fillWidth: true
        text: root.report
        color: Theme.error
        wrapMode: Text.Wrap
    }
}
