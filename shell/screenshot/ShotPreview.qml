pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../logic/screenshot.js" as S

// The floating preview every screenshot and screen recording ends in (never a new window): the
// capture, where it was saved, and Copy, Mark up, Open, Discard and a close button (Mark up and
// Open only when the uqview image viewer is installed; it's checked each time a preview shows).
// `uq-screenshot` calls
//   qs ipc -p /usr/share/uq/shell call screenshot present <file.png> <copied|none>
// once the file is saved (and, normally, already on the clipboard). `uq-record` calls
//   qs ipc -p /usr/share/uq/shell call screenshot presentVideo <file.mp4> <still.png|"">
// for a recording: the still of its first frame stands for it, Copy puts the file on the
// clipboard, and Open plays it in reelo (when installed). There is no Mark up for a video. It stays for SHOW_MS, or
// while the pointer is over it, and never takes keyboard focus; the window's input mask covers
// only the card, so clicks beside it reach the windows below. Hidden while locked.
PanelWindow {
    id: root

    readonly property int cardWidth: 340
    readonly property int imageMax: 200
    property var shot: null            // S.show() state, or null when nothing is showing
    property bool copyFailed: false
    property bool discarded: false
    property bool hasViewer: false
    readonly property bool shown: shot !== null && !Bridge.locked
    readonly property real dpr: screen ? screen.devicePixelRatio : 1

    function screenFor(monitor) {
        if (!monitor)
            return null;
        var list = Quickshell.screens;
        for (var i = 0; i < list.length; i++)
            if (list[i].name === monitor.name)
                return list[i];
        return null;
    }

    function open(path, copied) {
        return root.showState(S.show(path, copied));
    }
    function openVideo(path, thumb) {
        return root.showState(S.showVideo(path, thumb));
    }
    function showState(s) {
        if (s === null)
            return false;
        root.copyFailed = false;
        root.discarded = false;
        root.shot = s;
        viewerCheck.running = true;
        hideTimer.interval = S.SHOW_MS;
        hideTimer.restart();
        return true;
    }
    function close() {
        hideTimer.stop();
        root.shot = null;
    }
    function copy() {
        if (root.shot === null || root.discarded)
            return;
        copier.command = S.copyCommand(root.shot);
        copier.running = true;
        hideTimer.restart();
    }
    // Hands the capture to the viewer (detached, so it outlives the shell) and closes the preview.
    function view(markup) {
        if (root.shot === null || root.discarded || !root.hasViewer)
            return;
        Quickshell.execDetached(root.shot.video ? S.playerCommand(root.shot.path)
            : S.viewerCommand(root.shot.path, markup));
        root.close();
    }
    function discard() {
        if (root.shot === null)
            return;
        remover.command = ["rm", "-f", "--", root.shot.path];
        remover.running = true;
        root.discarded = true;
        hideTimer.interval = 1500;
        hideTimer.restart();
    }

    visible: shown
    // The main display when one is chosen, else the focused screen.
    screen: Outputs.primaryScreen(Quickshell.screens) || screenFor(Hyprland.focusedMonitor)
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-screenshot"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.bottom: true
    anchors.right: true
    margins.bottom: WindowLook.edgeRight + Theme.gapOut
    margins.right: WindowLook.edgeRight + Theme.gapOut
    implicitWidth: cardWidth
    implicitHeight: Math.max(1, card.implicitHeight)
    mask: Region { item: card }

    IpcHandler {
        target: "screenshot"

        // "ok", or "ignored" for a path that isn't an absolute .png path or while locked.
        function present(path: string, copied: string): string {
            if (Bridge.locked)
                return "ignored";
            return root.open(path, copied) ? "ok" : "ignored";
        }
        function presentVideo(path: string, thumb: string): string {
            if (Bridge.locked)
                return "ignored";
            return root.openVideo(path, thumb) ? "ok" : "ignored";
        }
        function dismiss(): string {
            root.close();
            return "ok";
        }
    }

    Timer {
        id: hideTimer
        interval: S.SHOW_MS
        onTriggered: {
            if (hover.hovered && !root.discarded) {
                hideTimer.restart();
                return;
            }
            root.close();
        }
    }
    onShotChanged: if (shot === null) hideTimer.interval = S.SHOW_MS
    onShownChanged: if (!shown) hideTimer.stop()

    Process {
        id: copier
        onExited: function (code) {
            root.copyFailed = code !== 0;
            if (code === 0 && root.shot !== null)
                root.shot = Object.assign({}, root.shot, { copied: true });
        }
    }
    Process { id: remover }
    Process {
        id: viewerCheck
        command: ["sh", "-c", "command -v " + (root.shot && root.shot.video ? S.PLAYER : S.VIEWER) + " >/dev/null"]
        onExited: function (code) {
            root.hasViewer = code === 0;
        }
    }

    // A small button: the primary one is filled with the accent, the others are outlined.
    component ShotButton: Rectangle {
        id: b
        property string label: ""
        property bool primary: false
        signal activated()

        implicitHeight: 28
        implicitWidth: bText.implicitWidth + Theme.gapIn * 5
        radius: Theme.radiusControl
        color: primary ? (bMouse.containsMouse ? Qt.lighter(Theme.accent, 1.12) : Theme.accent)
                       : (bMouse.containsMouse ? Theme.surfaceAlt : "transparent")
        Behavior on color { ColorAnimation { duration: Motion.fast } }
        border.color: primary ? Theme.accent : (activeFocus ? Theme.accent : Theme.border)
        border.width: primary ? 0 : 1
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: b.label
        Accessible.onPressAction: b.activated()
        Keys.onSpacePressed: b.activated()
        Keys.onReturnPressed: b.activated()

        UqText {
            id: bText
            anchors.centerIn: parent
            text: b.label
            baseBold: b.primary
            color: b.primary ? Theme.accentText : Theme.text
        }
        MouseArea {
            id: bMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: b.activated()
        }
    }

    Rectangle {
        id: card
        width: root.cardWidth
        implicitHeight: content.implicitHeight + Theme.gapOut * 2
        radius: Theme.radius
        color: Theme.surface
        border.color: Theme.border
        border.width: Theme.borderWidth
        Accessible.role: Accessible.Pane
        Accessible.name: root.shot && root.shot.video ? "Recording preview" : "Screenshot preview"

        HoverHandler { id: hover }

        ColumnLayout {
            id: content
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn * 2

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.gapIn
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0
                    UqText {
                        Layout.fillWidth: true
                        text: root.shot ? S.status(root.shot, root.discarded, root.copyFailed) : ""
                        baseBold: true
                        color: root.copyFailed ? Theme.error : Theme.text
                    }
                    UqText {
                        Layout.fillWidth: true
                        text: root.shot ? S.where(root.shot.path, Quickshell.env("HOME")) : ""
                        color: Theme.textMuted
                    }
                }
                ShotButton {
                    label: "✕"
                    Layout.alignment: Qt.AlignTop
                    onActivated: root.close()
                    Accessible.name: "Dismiss"
                }
            }

            Rectangle {
                Layout.fillWidth: true
                // The capture's own shape at the card's width, between 60 and imageMax tall.
                Layout.preferredHeight: Math.max(60, Math.min(root.imageMax,
                    img.implicitWidth > 0 ? width * img.implicitHeight / img.implicitWidth : 0))
                radius: Theme.radiusInner
                color: Theme.bg
                clip: true
                opacity: root.discarded ? 0.35 : 1

                Image {
                    id: img
                    anchors.fill: parent
                    source: !root.shot ? "" : (root.shot.video ? (root.shot.thumb ? S.fileUrl(root.shot.thumb) : "")
                        : S.fileUrl(root.shot.path))
                    asynchronous: true
                    cache: false
                    fillMode: Image.PreserveAspectFit
                    sourceSize.width: root.cardWidth * root.dpr
                    Accessible.role: Accessible.Graphic
                    Accessible.name: root.shot && root.shot.video ? "The recording's first frame" : "The screenshot"
                }
                // A recording: a play mark over its still.
                Rectangle {
                    visible: root.shot !== null && root.shot.video === true
                    anchors.centerIn: parent
                    width: 44
                    height: 44
                    radius: 22
                    color: Qt.rgba(0, 0, 0, 0.55)
                    UqText {
                        anchors.centerIn: parent
                        anchors.horizontalCenterOffset: 2
                        text: "▶"
                        color: "white"
                        font.pixelSize: 18
                    }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.shot && root.shot.video ? root.view(false) : root.copy()
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.gapIn
                visible: !root.discarded
                ShotButton {
                    label: root.shot && root.shot.copied && !root.copyFailed ? "Copy again" : "Copy"
                    primary: true
                    onActivated: root.copy()
                }
                ShotButton {
                    label: "Mark up"
                    visible: root.hasViewer && !(root.shot && root.shot.video)
                    onActivated: root.view(true)
                }
                ShotButton {
                    label: "Open"
                    visible: root.hasViewer
                    onActivated: root.view(false)
                }
                Item { Layout.fillWidth: true }
                ShotButton {
                    label: "Discard"
                    onActivated: root.discard()
                }
            }
        }
    }
}
