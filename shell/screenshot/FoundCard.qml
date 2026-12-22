pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Hyprland
import "../core"
import "../logic/screenshot.js" as S
import "../logic/colors.js" as Colors

// What `uqctl read` found on the screen or in a screenshot (Super+Shift+T, or Copy text on the
// screenshot card): the text, and what each QR code says. It is on the clipboard already; a link
// opens only when Open is pressed. `uqctl read` calls
//   qs ipc -p /usr/share/uq/shell call readscreen reading | found <json> | dismiss
// It sits where the screenshot card does, stays SHOW_MS or while the pointer is on it, and never
// takes the keyboard. Hidden while locked.
PanelWindow {
    id: root

    property var found: null           // S.found(), or null
    property bool reading: false
    readonly property bool shown: (reading || found !== null) && !Bridge.locked
    // It came up: the screenshot card gets out of its place (shell.qml).
    signal opened()

    function show(json) {
        var f = S.found(json);
        root.reading = false;
        if (f === null)
            return false;
        root.found = f;
        hideTimer.restart();
        root.opened();
        return true;
    }
    function close() {
        hideTimer.stop();
        root.reading = false;
        root.found = null;
    }
    // Over standard input: a Wi-Fi password isn't put on a command line.
    function copy(text) {
        copier.text = text;
        copier.stdinEnabled = true;
        copier.running = true;
        hideTimer.restart();
    }

    visible: shown
    screen: Outputs.primaryScreen(Quickshell.screens)
        || Quickshell.screens.find(function (s) { return Hyprland.focusedMonitor && s.name === Hyprland.focusedMonitor.name; }) || null
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-screenshot"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors.bottom: true
    anchors.right: true
    margins.bottom: WindowLook.edgeRight + Theme.gapOut
    margins.right: WindowLook.edgeRight + Theme.gapOut
    implicitWidth: 380
    implicitHeight: Math.max(1, card.implicitHeight)
    mask: Region { item: card }

    IpcHandler {
        target: "readscreen"

        function reading(): string {
            if (Bridge.locked)
                return "ignored";
            root.found = null;
            root.reading = true;
            hideTimer.restart();
            root.opened();
            return "ok";
        }
        function found(json: string): string {
            return !Bridge.locked && root.show(json) ? "ok" : "ignored";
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
            if (hover.hovered)
                hideTimer.restart();
            else
                root.close();
        }
    }
    onShownChanged: if (!shown) root.close()

    Process {
        id: copier
        property string text: ""
        command: ["wl-copy", "--type", "text/plain;charset=utf-8"]
        onStarted: {
            write(text);
            text = "";
            stdinEnabled = false;
        }
    }

    // A framed piece of what was read.
    component Piece: Rectangle {
        default property alias data: inner.data
        Layout.fillWidth: true
        implicitHeight: inner.implicitHeight + Theme.gapIn * 4
        radius: Theme.radiusInner
        color: Theme.surfaceAlt
        ColumnLayout {
            id: inner
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: Theme.gapIn * 2 }
            spacing: Theme.gapIn
        }
    }

    Rectangle {
        id: card
        width: root.implicitWidth
        implicitHeight: content.implicitHeight + Theme.gapOut * 2
        radius: Theme.radius
        color: Theme.surface
        border.color: Theme.border
        border.width: Theme.borderWidth
        Accessible.role: Accessible.Pane
        Accessible.name: root.found ? root.found.title : "Reading the screen"

        HoverHandler { id: hover }

        ColumnLayout {
            id: content
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: Theme.gapOut }
            spacing: Theme.gapIn * 2

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.gapIn
                UqText {
                    Layout.fillWidth: true
                    text: root.found ? root.found.title : "Reading…"
                    baseBold: true
                }
                ShotButton {
                    label: "✕"
                    Accessible.name: "Dismiss"
                    onActivated: root.close()
                }
            }
            UqText {
                Layout.fillWidth: true
                visible: text !== ""
                text: root.found ? root.found.note : ""
                wrapMode: Text.Wrap
                maximumLineCount: 4
                color: Theme.textMuted
            }

            // A picked colour, with the ways to write it.
            RowLayout {
                visible: root.found !== null && root.found.color !== ""
                Layout.fillWidth: true
                spacing: Theme.gapOut
                Rectangle {
                    Layout.preferredWidth: 64
                    Layout.fillHeight: true
                    radius: Theme.radiusInner
                    color: root.found && root.found.color !== "" ? root.found.color : "transparent"
                    border.color: Theme.border
                    border.width: 1
                }
                ColumnLayout {
                    spacing: Theme.gapIn
                    Repeater {
                        model: root.found ? Colors.written(root.found.color) : []
                        delegate: RowLayout {
                            id: way
                            required property var modelData
                            Layout.fillWidth: true
                            UqText {
                                Layout.fillWidth: true
                                text: way.modelData.text
                            }
                            ShotButton {
                                label: "Copy"
                                Accessible.name: "Copy as " + way.modelData.label
                                onActivated: root.copy(way.modelData.text)
                            }
                        }
                    }
                }
            }

            Repeater {
                // Three are plenty on a card; the first one is on the clipboard.
                model: root.found ? root.found.codes.slice(0, 3) : []
                delegate: Piece {
                    id: code
                    required property var modelData
                    UqText {
                        Layout.fillWidth: true
                        text: code.modelData.heading
                        baseBold: true
                    }
                    UqText {
                        Layout.fillWidth: true
                        text: code.modelData.kind === "wifi"
                            ? (code.modelData.secret !== "" ? "Password: " + code.modelData.secret : "No password") : code.modelData.data
                        wrapMode: Text.WrapAnywhere
                        maximumLineCount: 4
                        color: Theme.textMuted
                    }
                    RowLayout {
                        spacing: Theme.gapIn
                        ShotButton {
                            visible: code.modelData.kind === "link"
                            label: "Open"
                            primary: true
                            onActivated: {
                                Quickshell.execDetached(["xdg-open", code.modelData.data]);
                                root.close();
                            }
                        }
                        ShotButton {
                            visible: code.modelData.kind === "wifi" && code.modelData.secret !== ""
                            label: "Copy password"
                            primary: true
                            onActivated: root.copy(code.modelData.secret)
                        }
                        ShotButton {
                            label: "Copy"
                            onActivated: root.copy(code.modelData.data)
                        }
                    }
                }
            }

            Piece {
                visible: root.found !== null && root.found.text !== ""
                UqText {
                    Layout.fillWidth: true
                    text: root.found ? root.found.text : ""
                    wrapMode: Text.Wrap
                    maximumLineCount: 10
                }
                ShotButton {
                    // With a code beside it, the code went on the clipboard.
                    visible: root.found !== null && root.found.copied !== "text"
                    label: "Copy text"
                    onActivated: root.copy(root.found.text)
                }
            }
        }
    }
}
