pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../logic/quickui.js" as U
import "../logic/quickedit.js" as E
import "../osk"

// Quick settings (the Control Center): a 380 px panel, at most ~70% of the screen tall, with a
// tab strip (Sound, Network, Display, System, Apps), the selected tab's groups in a scrolling
// column, and under every tab a button that opens that tab's page of Settings, and Edit, which moves
// and hides the parts (ArrangeBar.qml, QuickPart.qml). The selected tab stays while the panel is
// open and is kept for the next open; Apps shows only while an app tile has loaded. Keys: the
// strip takes Left / Right / Home / End, and Ctrl+Tab / Ctrl+Shift+Tab (or Ctrl+Page Down /
// Page Up) switch tabs from anywhere in the panel. Hung under the Status island's button when opened from it (on that island's screen),
// else top-right of the focused monitor (SUPER+A, IPC). Which surface is open lives in
// Surfaces; this closes on a click outside (HyprlandFocusGrab), Esc, lock, or its monitor going.
PanelWindow {
    id: root

    readonly property bool shown: Surfaces.open === "quicksettings" && !Bridge.locked
    // The focused monitor at the moment the surface opened, so an open surface stays put when
    // the cursor (and Hyprland's focus) crosses to another output. Followed live only while hidden.
    property var openedOn: null
    readonly property var target: Surfaces.screen ? Surfaces.screen
        : (openedOn ? openedOn : screenFor(Hyprland.focusedMonitor))
    readonly property int panelWidth: 380
    readonly property int maxHeight: Math.round((screen ? screen.height : 1080) * 0.7)
    // Where the bar puts its islands: Bar.qml's top margin plus its island height.
    readonly property int barBottom: WindowLook.gapTop + BarLayout.unit

    // The tab the user picked; `tab` is what shows (the first tab while the picked one is hidden).
    property string selectedTab: "sound"
    // How the person arranged it: the parts' order, the hidden ones, and whether they are being
    // arranged now (the pencil at the bottom).
    readonly property var prefs: Settings.values && Settings.values.quick ? Settings.values.quick : ({})
    readonly property var partOrder: prefs.order || []
    readonly property var partsHidden: prefs.hidden || []
    property bool editing: false
    property string problem: ""
    function save(key, value) {
        root.problem = "";
        Bridge.call("SetSetting", [key, value]).catch(function (e) {
            root.problem = "That wasn't saved: " + e;
            console.warn("uq[QUICK-001] arranging quick settings: " + e);
        });
    }
    readonly property var shownTabs: {
        var off = E.emptyTabs(partsHidden, editing);
        if (!apps.shown)
            off.apps = true;
        return U.shownTabs(off);
    }
    readonly property string tab: U.currentTab(shownTabs, selectedTab)
    readonly property Item currentPage: tab === "network" ? networkPage
        : tab === "display" ? displayPage
        : tab === "system" ? systemPage
        : tab === "apps" ? appsPage
        : soundPage

    property int placeX: Theme.gapOut
    property int placeY: barBottom + Theme.gapIn

    // The window stays mapped between uses, so opening it only shows the card: mapping a fresh
    // layer surface made the shell wait 30 to 40 ms on the first frame of every open. Hidden, it
    // takes no input and no keyboard and draws nothing. It stays on the top layer, as the bar does,
    // because Hyprland on some machines keeps a layer where it was mapped when the client asks to move it.
    visible: true
    mask: shown ? cardMask : noMask
    readonly property Region cardMask: Region { item: content }
    readonly property Region noMask: Region { width: 0; height: 0 }
    screen: target
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "uq-quick"
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.top: true
    anchors.left: true
    margins.top: placeY
    margins.left: placeX
    implicitWidth: panelWidth
    implicitHeight: Math.min(maxHeight, layout.implicitHeight + Theme.gapOut * 2)

    function screenFor(monitor) {
        if (!monitor)
            return null;
        var list = Quickshell.screens;
        for (var i = 0; i < list.length; i++)
            if (list[i].name === monitor.name)
                return list[i];
        return null;
    }

    // Right edge under the anchor (the Status island's button), kept on screen; with no anchor,
    // top-right of the screen. The anchor's scene position is in its bar window, which sits at
    // Bar.qml's margins.
    function place() {
        var a = Surfaces.anchor;
        var sw = screen ? screen.width : 1280;
        var x = sw - panelWidth - WindowLook.edgeRight, y = barBottom;
        if (a && typeof a.mapToItem === "function") {
            var p = a.mapToItem(null, a.width, a.height);
            x = WindowLook.edgeLeft + Math.round(p.x) + Theme.gapIn - panelWidth;
            y = WindowLook.gapTop + Math.round(p.y);
        }
        placeX = Math.max(0, Math.min(x, sw - panelWidth));
        placeY = y + Theme.gapIn;
    }

    function wipe() {
        editing = false;
        problem = "";
        audio.wipe();
        network.wipe();
        brightness.wipe();
        apps.wipe();
        flick.contentY = 0;
    }

    function selectTab(key) {
        if (key === "" || key === tab)
            return;
        selectedTab = key;
        flick.contentY = 0;
    }

    onShownChanged: {
        grabIncludesBar = false;
        if (shown)
            barJoinsGrab.restart();
        openedOn = shown ? screenFor(Hyprland.focusedMonitor) : null;
        wipe();
        if (shown) {
            place();
            Qt.callLater(tabBar.focusCurrent);
        }
    }
    onScreenChanged: if (shown) place()

    Connections {
        target: Bridge
        function onLockedChanged() {
            if (Bridge.locked) {
                root.wipe();
                Surfaces.lock();
            }
        }
    }
    Connections {
        target: Quickshell
        // Close if our monitor was unplugged.
        function onScreensChanged() {
            if (!root.shown)
                return;
            var mine = Surfaces.screen ? Surfaces.screen : root.openedOn;
            if (!mine)
                return;
            var list = Quickshell.screens;
            for (var i = 0; i < list.length; i++)
                if (list[i] === mine)
                    return;
            Surfaces.close();
        }
    }
    Connections {
        target: Surfaces
        function onWipe(surface) {
            if (surface === "quicksettings")
                root.wipe();
        }
    }

    HyprlandFocusGrab {
        // The bar window is included so a click on the Status button toggles the panel closed
        // instead of clearing the grab and reopening it. It joins a moment after the grab starts:
        // Hyprland hands the keyboard to the first window on a new grab's list, in no set order,
        // and the bar takes no keyboard, so opening from the button left typing going nowhere.
        windows: root.grabIncludesBar && Surfaces.anchor && Surfaces.anchor.barWindow
            ? [root, Surfaces.anchor.barWindow] : [root]
        active: root.shown
        onCleared: Surfaces.close()
    }
    property bool grabIncludesBar: false
    Timer {
        id: barJoinsGrab
        interval: 150
        onTriggered: root.grabIncludesBar = root.shown
    }

    UqCard {
        id: content
        anchors.fill: parent
        // Comes and goes here, since the compositor no longer maps and unmaps the window.
        shown: root.shown
        focus: true
        Accessible.role: Accessible.Pane
        Accessible.name: "Quick settings"
        Keys.onEscapePressed: Surfaces.close()
        // Switch tabs from anywhere in the panel; focus follows to the strip, since the item that
        // had it may be on the tab just hidden.
        Keys.onPressed: function (event) {
            if (!(event.modifiers & Qt.ControlModifier))
                return;
            var step = 0;
            if (event.key === Qt.Key_Backtab || (event.key === Qt.Key_Tab && (event.modifiers & Qt.ShiftModifier))
                    || event.key === Qt.Key_PageUp)
                step = -1;
            else if (event.key === Qt.Key_Tab || event.key === Qt.Key_PageDown)
                step = 1;
            if (step === 0)
                return;
            tabBar.go(step);
            event.accepted = true;
        }

        // The keyboard moved to a control below (or above) the visible part: bring it into view.
        Window.onActiveFocusItemChanged: scrollHint.reveal(Window.activeFocusItem)

        ScrollHint {
            id: scrollHint
            flick: flick
            // `flick` sits inside the layout below: the same offset.
            x: layout.x + flick.x + flick.width + Math.round((Theme.gapOut - width) / 2)
            y: layout.y + flick.y + (flick.height - height) * (flick.contentY / Math.max(1, flick.contentHeight - flick.height))
            z: 1
        }

        ColumnLayout {
            id: layout
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapOut

            QuickTabs {
                id: tabBar
                Layout.fillWidth: true
                tabs: root.shownTabs
                current: root.tab
                onChosen: function (key) { root.selectTab(key); }
            }

            Flickable {
                id: flick
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 0
                Layout.preferredHeight: root.currentPage.implicitHeight
                clip: true
                contentWidth: width
                contentHeight: root.currentPage.implicitHeight
                boundsBehavior: Flickable.StopAtBounds

                // One column per tab; only the shown tab's column is visible (and in the Tab
                // chain). Every group stays loaded, so their state lives as before.
                Item {
                    width: flick.width
                    height: root.currentPage.implicitHeight

                    GridLayout {
                        id: soundPage
                        columns: 1
                        width: parent.width
                        visible: root.tab === "sound"
                        rowSpacing: Theme.gapOut
                        Accessible.role: Accessible.Pane
                        Accessible.name: "Sound"

                        Part {
                            partId: "soundapps"
                            AppVolumes {
                                id: volumes
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }
                        Part {
                            partId: "sound"
                            AudioGroup {
                                id: audio
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }
                    }

                    GridLayout {
                        id: networkPage
                        columns: 1
                        width: parent.width
                        visible: root.tab === "network"
                        rowSpacing: Theme.gapOut
                        Accessible.role: Accessible.Pane
                        Accessible.name: "Network"

                        Part {
                            partId: "network"
                            NetworkGroup {
                                id: network
                                Layout.fillWidth: true
                                active: root.shown
                                onSetupRequested: settingsEntry.openPage("network")
                            }
                        }

                        Part {
                            partId: "vpn"
                            VpnGroup {
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }

                        Part {
                            partId: "bluetooth"
                            BluetoothGroup {
                                Layout.fillWidth: true
                                onSetupRequested: settingsEntry.openPage("bluetooth")
                            }
                        }
                    }

                    GridLayout {
                        id: displayPage
                        columns: 1
                        width: parent.width
                        visible: root.tab === "display"
                        rowSpacing: Theme.gapOut
                        Accessible.role: Accessible.Pane
                        Accessible.name: "Display"

                        Part {
                            partId: "brightness"
                            BrightnessGroup {
                                id: brightness
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }

                        Part {
                            partId: "night"
                            NightGroup {
                                Layout.fillWidth: true
                            }
                        }

                        Part {
                            partId: "theme"
                            ThemeGroup {
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }
                    }

                    GridLayout {
                        id: systemPage
                        columns: 1
                        width: parent.width
                        visible: root.tab === "system"
                        rowSpacing: Theme.gapOut
                        Accessible.role: Accessible.Pane
                        Accessible.name: "System"

                        Part {
                            partId: "power"
                            PowerGroup {
                                Layout.fillWidth: true
                            }
                        }

                        Part {
                            partId: "session"
                            SessionGroup {
                                Layout.fillWidth: true
                                screen: root.target
                            }
                        }

                        Part {
                            partId: "shutdown"
                            ShutdownGroup {
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }

                        Part {
                            partId: "profile"
                            ProfileGroup {
                                Layout.fillWidth: true
                                active: root.shown
                            }
                        }
                    }

                    GridLayout {
                        id: appsPage
                        columns: 1
                        width: parent.width
                        visible: root.tab === "apps"
                        rowSpacing: Theme.gapOut
                        Accessible.role: Accessible.Pane
                        Accessible.name: "Apps"

                        // Tiles from other apps; the tab hides while there are none.
                        Part {
                            partId: "apps"
                            AppsGroup {
                                id: apps
                                Layout.fillWidth: true
                                onScreen: root.shown
                            }
                        }
                    }
                }
            }

            ErrorLine {
                Layout.fillWidth: true
                visible: root.problem !== ""
                text: root.problem
                copyText: root.problem
                wrapMode: Text.WordWrap
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.gapIn
                SettingsEntry {
                    id: settingsEntry
                    objectName: "settingsEntry"
                    visible: !root.editing
                    readonly property var link: U.tabSettings(root.tab)
                    Layout.fillWidth: true
                    page: link.page
                    label: link.label
                }
                ArrangeBar {
                    order: root.partOrder
                    hidden: root.partsHidden
                    editing: root.editing
                    onEditingChosen: function (on) { root.editing = on; }
                    onSaveAsked: function (key, value) { root.save(key, value); }
                }
            }
        }
    }

    component Part: QuickPart {
        order: root.partOrder
        hidden: root.partsHidden
        editing: root.editing
        onOrderChosen: function (next) { root.save("quick.order", next); }
        onHiddenChosen: function (next) { root.save("quick.hidden", next); }
    }

    // A controller's d-pad steps over what is in here.
    PanelWalker {
        window: root
        active: root.shown
    }
}
