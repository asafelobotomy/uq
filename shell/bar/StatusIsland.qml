import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import Quickshell.Bluetooth
import Quickshell.Networking
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Services.SystemTray
import Quickshell.Services.UPower
import "../core"
import "../services"
import "../widgets"
import "../logic/barparts.js" as Parts
import "../logic/edges.js" as Edges
import "../logic/net.js" as Net
import "../logic/tray.js" as Tray
import "../notif"
import "../quick"
import "islands"
import "status"

// Widgets from other apps, tray, media, network/VPN, Bluetooth, audio, battery and the
// quick-settings button. Each of its own icons opens a dropdown under it (status/): the network
// its Wi-Fi list and VPNs, the lock (there while a VPN is up) the VPN's name, type, server,
// addresses and where the internet sees the computer, Bluetooth its devices, the speaker the
// volumes and devices, the battery its charge and the power profile, the media icon what is
// playing. Other apps' tray icons move to the Tray island while it is on the bar (as media moves
// to Now playing).
// Tray tooltips, track titles, SSIDs and VPN names are untrusted: they only reach UqText.
Island {
    id: root
    property var screen: null
    readonly property int iconSize: 18
    readonly property int cell: 26

    // Sizes: Icon is the quick settings button; Small adds the battery (else the network);
    // Medium shows network, sound, battery (with its level) and the button; Large adds the
    // volume level, then, in what is left, widgets from other apps, media and tray icons.
    readonly property bool wideTier: size === "medium" || size === "large"
    // What its settings leave out (shell.bar.options.status; quick settings always shows).
    readonly property var opts: BarLayout.options.status || ({})
    readonly property bool batteryShown: battery !== null && Parts.on(opts, "battery")
    // Where the network icon and the VPN lock have room: not at Icon, and at Small only without a battery.
    readonly property bool netTier: !isIcon && (size !== "small" || !batteryShown)
    readonly property bool showVpn: netTier && vpnActive && Parts.on(opts, "vpn")
    // Bluetooth shows while it is on, where there is room for it.
    readonly property var btAdapter: Bluetooth.defaultAdapter
    readonly property bool btConnected: {
        var ds = btAdapter && btAdapter.enabled ? btAdapter.devices.values : [];
        for (var i = 0; i < ds.length; i++)
            if (ds[i] && ds[i].connected)
                return true;
        return false;
    }
    readonly property bool showBt: !!btAdapter && btAdapter.enabled && Parts.on(opts, "bluetooth")
        && (size === "large" || (size === "medium" && !batteryShown))
    readonly property real fixedWidth: {
        var w = 0, n = 0;
        var parts = [recordItem, privacyItem, netItem, vpnButton, btItem, audioItem, batteryItem, quickButton];
        for (var i = 0; i < parts.length; i++)
            if (parts[i].visible) {
                w += parts[i].implicitWidth > 0 ? parts[i].implicitWidth : parts[i].Layout.preferredWidth;
                n++;
            }
        return w + Math.max(0, n - 1) * Theme.gapIn;
    }
    readonly property real spare: size === "large"
        ? Math.max(0, room - fixedWidth - Theme.gapIn) : 0
    readonly property bool showWidgets: size === "large" && widgetHost.wanted && widgetHost.implicitWidth + Theme.gapIn <= spare
    readonly property real afterWidgets: spare - (showWidgets ? widgetHost.implicitWidth + Theme.gapIn : 0)
    readonly property bool showMedia: size === "large" && player !== null && !BarLayout.placed("media") && Parts.on(opts, "media")
        && afterWidgets >= cell + Theme.gapIn
    readonly property int trayRoom: Math.max(0, Math.floor((afterWidgets - (showMedia ? cell + Theme.gapIn : 0)) / (cell + Theme.gapIn)))
    readonly property var trayShown: {
        if (size !== "large" || BarLayout.placed("tray"))
            return [];
        var all = SystemTray.items.values;
        var bell = Tray.notifiBell(NotifBackend.backend, Tray.find(all, Tray.NOTIFI));
        return Tray.shownItems(all, { notifiBell: bell, securityIcon: BarLayout.placed("security") }).slice(0, trayRoom);
    }

    // --- media: the playing player, else the first (as Now playing), so a paused track can be
    // resumed from here ---
    readonly property var player: {
        var ps = Mpris.players.values;
        for (var i = 0; i < ps.length; i++)
            if (ps[i].isPlaying)
                return ps[i];
        return ps.length > 0 ? ps[0] : null;
    }
    readonly property bool playing: player !== null && player.isPlaying
    property var wheelAcc: ({ media: 0, volume: 0 })

    // --- network ---
    readonly property var netDevice: {
        var ds = Networking.devices.values, wired = null;
        for (var i = 0; i < ds.length; i++) {
            if (!ds[i].connected)
                continue;
            if (ds[i].type === DeviceType.Wifi)
                return ds[i];
            if (ds[i].type === DeviceType.Wired && wired === null)
                wired = ds[i];
        }
        return wired;
    }
    readonly property real wifiStrength: {
        if (!netDevice || netDevice.type !== DeviceType.Wifi)
            return 0;
        var ns = netDevice.networks.values;
        for (var i = 0; i < ns.length; i++)
            if (ns[i].connected)
                return ns[i].signalStrength;
        return 0;
    }
    readonly property string netIcon: !netDevice ? "network-offline-symbolic"
        : (netDevice.type === DeviceType.Wifi ? Net.wifiIcon(wifiStrength) : "network-wired-symbolic")

    // The VPN, read once for every screen (services/VpnStatus.qml).
    readonly property bool vpnActive: VpnStatus.vpnActive
    readonly property string vpnLabel: VpnStatus.vpnLabel
    readonly property var ip: Bridge.publicIp
    readonly property string country: ip && ip.country_code && !Bridge.sharing ? String(ip.country_code) : ""

    // The lock: the icon theme's VPN icon (a padlock in Papirus, Breeze and Adwaita), or its
    // plain padlock.
    readonly property string vpnIcon: Quickshell.iconPath("network-vpn-symbolic", true) !== ""
        ? "network-vpn-symbolic" : "changes-prevent-symbolic"
    readonly property string btIcon: {
        var want = btConnected ? "bluetooth-active-symbolic" : "bluetooth-symbolic";
        return Quickshell.iconPath(want, true) !== "" ? want : "bluetooth";
    }
    readonly property var vpnRows: Net.vpnRows(vpnLabel, VpnStatus.vpnConn ? VpnStatus.nmDetails : null,
        VpnStatus.tsDetails, ip, Bridge.sharing, VpnStatus.torrentVpn, VpnStatus.vpnLeaks)
    readonly property bool ipLookupOn: !(Settings.values.privacy && Settings.values.privacy.public_ip_lookup === false)

    // --- audio ---
    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var sinkAudio: sink ? sink.audio : null
    PwObjectTracker {
        objects: root.sink ? [root.sink] : []
    }

    // --- battery ---
    readonly property var battery: {
        var ds = UPower.devices.values;
        for (var i = 0; i < ds.length; i++)
            if (ds[i].isLaptopBattery)
                return ds[i];
        var d = UPower.displayDevice;
        return d && d.isLaptopBattery ? d : null;
    }

    // --- dropdowns: one at a time, under the icon that asked; a second click closes it ---
    LazyPopup {
        id: drop
    }
    function toggleDrop(button, body) {
        if (drop.open && drop.anchorItem === button) {
            drop.hide();
            return;
        }
        if (button === vpnButton)
            VpnStatus.refreshDetails();
        drop.show(button, body);
    }
    function dropOpen(button) {
        return drop.open && drop.anchorItem === button;
    }
    Component {
        id: vpnDetails
        VpnDetails {
            icon: root.vpnIcon
            iconSize: root.iconSize
            active: root.vpnActive
            rows: root.vpnRows
            ipLookupOn: root.ipLookupOn
        }
    }
    Component {
        id: netDrop
        DropFrame {
            id: netFrame
            settingsLabel: "Network settings…"
            settingsPage: "network"
            emptyText: "No network device found."
            onDismissed: drop.hide()
            NetworkGroup {
                Layout.fillWidth: true
                active: true
                onSetupRequested: netFrame.openSettings()
            }
            VpnGroup {
                Layout.fillWidth: true
                active: true
            }
        }
    }
    Component {
        id: btDrop
        DropFrame {
            id: btFrame
            settingsLabel: "Bluetooth settings…"
            settingsPage: "bluetooth"
            emptyText: "No Bluetooth adapter found."
            onDismissed: drop.hide()
            BluetoothGroup {
                Layout.fillWidth: true
                onSetupRequested: btFrame.openSettings()
            }
        }
    }
    Component {
        id: soundDrop
        DropFrame {
            settingsLabel: "Sound settings…"
            settingsPage: "sound"
            onDismissed: drop.hide()
            AudioGroup {
                Layout.fillWidth: true
                active: true
            }
        }
    }
    Component {
        id: powerDrop
        DropFrame {
            settingsLabel: "Power settings…"
            settingsPage: "power"
            onDismissed: drop.hide()
            PowerGroup {
                Layout.fillWidth: true
            }
        }
    }
    Component {
        id: mediaDrop
        MediaDrop {
            player: root.player
        }
    }

    // A widget's popup, or the widgets that didn't fit, under their icon: an island popup, so it
    // takes the keyboard (Esc closes it) and replaces any other bar popup.
    LazyPopup {
        id: widgetPopup
    }
    Component {
        id: overflowList
        WidgetOverflow {
            overflow: widgetHost.overflow
            cell: root.cell
        }
    }

    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: Theme.gapIn

        // Widgets from other apps (Phase 4 spec §2.2): up to 4 icons, the rest under "…".
        WidgetHost {
            id: widgetHost
            kind: "bar"
            cell: root.cell
            readonly property bool wanted: loadedCount > 0 || overflow.length > 0
            visible: root.showWidgets
            Layout.preferredWidth: implicitWidth
            Layout.preferredHeight: root.cell
            onPopupRequested: function (slot, open) {
                if (open && slot.popup)
                    widgetPopup.show(slot, slot.popup, slot.ctx);
                else if (widgetPopup.anchorItem === slot)
                    widgetPopup.hide();
            }
            onOverflowClicked: function (anchor) {
                if (widgetPopup.open && widgetPopup.anchorItem === anchor)
                    widgetPopup.hide();
                else
                    widgetPopup.show(anchor, overflowList);
            }
        }

        // A screen recording: the time and a stop button (status/RecordButton.qml).
        RecordButton {
            id: recordItem
            cell: root.cell
        }

        // The microphone, a camera or the screen in use: which, and a click says by what.
        PrivacyButton { id: privacyItem; cell: root.cell; iconSize: root.iconSize
            open: root.dropOpen(privacyItem); onClicked: root.toggleDrop(privacyItem, details) }

        // tray: as many as fit at Large (icons uQ already shows elsewhere stay out, logic/tray.js),
        // unless the Tray island is on the bar
        Repeater {
            model: root.trayShown
            delegate: TrayIcon {
                cell: root.cell
                iconSize: root.iconSize
                Layout.preferredWidth: root.cell
                Layout.preferredHeight: root.cell
            }
        }

        // media (left to the Now playing island while that is on the bar): a click shows what is
        // playing, a middle click plays or pauses, the wheel skips to the next track
        StatusButton {
            id: mediaItem
            objectName: "mediaButton"
            visible: root.showMedia
            cell: root.cell
            open: root.dropOpen(mediaItem)
            name: root.player ? (root.playing ? "Playing: " : "Paused: ") + String(root.player.trackTitle || "") : "Media"
            onClicked: root.toggleDrop(mediaItem, mediaDrop)
            onMiddleClicked: if (root.player && root.player.canTogglePlaying) root.player.togglePlaying()
            onWheeled: (d) => { root.wheelAcc.media = Edges.runWheelSteps(root.wheelAcc.media, d, () => { if (root.player && root.player.canGoNext) root.player.next(); }); }
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                source: Quickshell.iconPath(root.playing ? "media-playback-pause-symbolic" : "media-playback-start-symbolic", true)
            }
        }

        // network
        StatusButton {
            id: netItem
            objectName: "netButton"
            visible: root.netTier && Parts.on(root.opts, "network")
            cell: root.cell
            open: root.dropOpen(netItem)
            name: "Network: " + (!root.netDevice ? "not connected"
                : (root.netDevice.type === DeviceType.Wifi ? "Wi-Fi" : "wired"))
            onClicked: root.toggleDrop(netItem, netDrop)
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                source: Quickshell.iconPath(root.netIcon, true)
            }
        }
        // The VPN: a lock, the same size and kind as the icons beside it.
        StatusButton {
            id: vpnButton
            objectName: "vpnLock"
            visible: root.showVpn
            cell: root.cell
            open: root.dropOpen(vpnButton)
            name: "VPN: " + root.vpnLabel
            onClicked: root.toggleDrop(vpnButton, vpnDetails)
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                source: Quickshell.iconPath(root.vpnIcon, true)
            }
        }

        // Bluetooth
        StatusButton {
            id: btItem
            objectName: "btButton"
            visible: root.showBt
            cell: root.cell
            open: root.dropOpen(btItem)
            name: root.btConnected ? "Bluetooth: a device is connected" : "Bluetooth: on"
            onClicked: root.toggleDrop(btItem, btDrop)
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                source: Quickshell.iconPath(root.btIcon, true)
            }
        }

        // audio: a click shows the volumes and devices, a middle click mutes, the wheel changes
        // the volume
        StatusButton {
            id: audioItem
            objectName: "audioButton"
            visible: root.wideTier && root.sinkAudio !== null && Parts.on(root.opts, "sound")
            cell: root.cell
            open: root.dropOpen(audioItem)
            name: "Sound: " + (root.sinkAudio ? (root.sinkAudio.muted ? "muted"
                : Math.round(root.sinkAudio.volume * 100) + "%") : "no output")
            onClicked: root.toggleDrop(audioItem, soundDrop)
            onMiddleClicked: if (root.sinkAudio) root.sinkAudio.muted = !root.sinkAudio.muted
            onWheeled: (d) => { root.wheelAcc.volume = Edges.runWheelSteps(root.wheelAcc.volume, d, () => { if (root.sinkAudio) root.sinkAudio.volume = Net.stepVolume(root.sinkAudio.volume, d); }); }
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                opacity: root.sinkAudio && root.sinkAudio.muted ? 0.5 : 1
                source: Quickshell.iconPath(root.sinkAudio
                    ? Net.volumeIcon(root.sinkAudio.volume, root.sinkAudio.muted)
                    : "audio-volume-muted-symbolic", true)
            }
            UqText {
                visible: root.size === "large"
                text: root.sinkAudio ? Math.round(root.sinkAudio.volume * 100) + "%" : ""
                color: root.sinkAudio && root.sinkAudio.muted ? Theme.textMuted : Theme.text
            }
        }

        // battery
        StatusButton {
            id: batteryItem
            objectName: "batteryButton"
            visible: !root.isIcon && root.batteryShown
            cell: root.cell
            open: root.dropOpen(batteryItem)
            name: "Battery: " + (root.battery ? Net.batteryPct(root.battery.percentage) + "%" : "")
            onClicked: root.toggleDrop(batteryItem, powerDrop)
            IconImage {
                implicitSize: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                source: root.battery ? Quickshell.iconPath(root.battery.iconName, true) : ""
            }
            UqText {
                visible: root.wideTier
                text: root.battery ? Net.batteryPct(root.battery.percentage) + "%" : ""
            }
        }

        // Quick settings: opens QuickSettings under this button, on this island's screen.
        UqPick {
            id: quickButton
            objectName: "quickButton"
            // Read by QuickSettings: its focus grab includes this bar so a second click toggles it shut.
            readonly property var barWindow: root.QsWindow.window
            readonly property bool open: Surfaces.open === "quicksettings" && Surfaces.anchor === quickButton
            Layout.preferredWidth: root.cell
            Layout.preferredHeight: root.cell
            radius: Theme.radiusControl
            selected: open
            hovered: quickMouse.containsMouse
            rest: Theme.surfaceAlt
            Accessible.role: Accessible.Button
            Accessible.name: "Quick settings"
            Accessible.onPressAction: Surfaces.toggle("quicksettings", root.screen, quickButton)
            UqText {
                anchors.centerIn: parent
                text: "⚙"
                color: quickButton.open ? Theme.accentText : Theme.textMuted
            }
            MouseArea {
                id: quickMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: Surfaces.toggle("quicksettings", root.screen, quickButton)
            }
        }
    }
}
