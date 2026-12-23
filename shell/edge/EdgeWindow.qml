pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import Quickshell.Widgets
import "../core"
import "../logic/edges.js" as Edges

// One screen edge's indicator (EdgeIndicators.qml makes two per screen). It exists only while
// there is something out of view on its side (a window wholly on screen can be clicked where it
// is, so it gets no indicator), and only on the part of the edge no other screen touches.
// Hidden, it is a transparent strip Theme.borderWidth wide that takes pointer input only there
// and never keyboard focus; reaching it brings in the near edge of a window frame, as if that
// window sat just off screen (at the neighbour's own top and height, framed with the live window
// look: Hyprland's border width, rounding, gaps and border colours, see core/WindowLook), and
// slides out a tab at the pointer's height with the neighbour's app icon (and its workspace
// number when it is on another workspace). With shell.edge_titles the tab shows the window's title too, except while the
// screen is shared. With shell.edge_style "peek" there is no tab: a slice of the neighbour
// window itself sits at the edge, like the frame the scrolling layout leaves of a half-width
// column; it stands there while the current window is fullscreen (or maximized) and hides the
// neighbour, and otherwise comes out when the pointer reaches the edge. A click anywhere on it,
// or each wheel notch, focuses that neighbour.
PanelWindow {
    id: win

    required property var edge        // the EdgeIndicators scope
    required property var display     // the ShellScreen; read instead of `screen`, which the
                                      // window re-announces as it maps (a binding loop)
    required property string side     // "left" | "right"

    readonly property bool left: side === "left"
    readonly property var monitor: display ? Hyprland.monitorFor(display) : null
    readonly property int wsId: monitor && monitor.activeWorkspace ? monitor.activeWorkspace.id : 0
    // The window a wheel step just went to, used as the reference until Hyprland's own focus
    // history catches up (cleared shortly after the last step and when the pointer leaves).
    property string stepRef: ""
    // What is on this side (Edges.neighbour), recomputed after its inputs change rather than as
    // a binding: reading Hyprland's workspace list can update it mid-evaluation (a binding loop).
    property var target: null
    // Peek style: the slice stands at the edge without the pointer (see Edges.peekWanted).
    property bool standing: false
    // The neighbour's HyprlandToplevel, whose `wayland` handle the slice captures.
    property var targetToplevel: null
    function recompute() {
        var ids = win.edge.monitorWorkspaces(win.monitor ? win.monitor.name : "");
        var ref = win.stepRef === "" ? null : win.stepRef;
        var d = win.display;
        var mon = d ? { x: d.x, y: d.y, width: d.width, height: d.height } : null;
        var t = Edges.neighbour(win.edge.windows, win.wsId, win.side, ids, ref, mon);
        win.target = t;
        win.standing = win.peekStyle && Edges.peekWanted(win.edge.windows, win.wsId, t, mon, ref);
        win.targetToplevel = win.peekStyle && t ? win.edge.toplevelFor(t.address) : null;
    }
    function schedule() {
        Qt.callLater(win.recompute);
    }
    onWsIdChanged: schedule()
    onStepRefChanged: schedule()
    onMonitorChanged: schedule()
    Component.onCompleted: schedule()
    Connections {
        target: win.edge
        function onWindowsChanged() { win.schedule(); }
        function onWsSerialChanged() { win.schedule(); }
        function onStyleChanged() { win.schedule(); }
    }
    readonly property bool peekStyle: edge.style === "peek"
    // Peek style: the slice is out (standing, or reached by the pointer).
    readonly property bool peekShown: peekStyle && (standing || revealed)
    readonly property var span: Edges.freeSpan(Quickshell.screens, display, side)
    readonly property bool sharing: Bridge.sharing
    readonly property string targetLabel: Edges.label(target, sharing, side)

    property bool revealed: false
    property real tabY: 0
    property real wheelAcc: 0

    readonly property int stripWidth: Math.max(1, Theme.borderWidth)
    readonly property int iconSize: Theme.fontSize * 2
    readonly property int pad: Theme.gapIn
    readonly property int titleMax: Theme.fontSize * 20
    // The slice: like the part of a half-width column the scrolling layout leaves in view, a gap
    // and then the window's near edge, framed as Hyprland frames windows.
    readonly property int peekWidth: Theme.gapOut * 8
    // Where this surface's top sits on the screen, in global layout pixels: below the space the
    // bar reserves (Hyprland's `reserved`, [left, top, right, bottom]) unless it ignores it.
    readonly property real layerTop: {
        var d = win.display, sp = win.span, top = (d ? d.y : 0) + (sp ? sp.top : 0);
        if (exclusionMode === ExclusionMode.Ignore)
            return top;
        var o = win.monitor ? win.monitor.lastIpcObject : null;
        var r = o && o.reserved && o.reserved.length >= 2 ? Number(o.reserved[1]) || 0 : 0;
        return top + Math.max(0, r - (sp ? sp.top : 0));
    }
    // The neighbour's frame (its border included) top and bottom on this surface: where the
    // window really is, or inside the screen's gaps when its size isn't known.
    readonly property real frameTop: {
        var t = win.target, b = WindowLook.border;
        if (t && t.h > 0)
            return Math.max(0, Math.min(t.y - b - win.layerTop, win.height - WindowLook.gapBottom - b * 2));
        return WindowLook.gapTop;
    }
    readonly property real frameBottom: {
        var t = win.target, b = WindowLook.border;
        if (t && t.h > 0)
            return Math.max(frameTop + b * 2, Math.min(t.y + t.h + b - win.layerTop, win.height));
        return win.height - WindowLook.gapBottom;
    }
    // Tab style: how much of the off-screen window's frame comes into view.
    readonly property int sliverWidth: Theme.gapIn * 2

    screen: display
    visible: edge.enabled && target !== null && span !== null
    onVisibleChanged: if (!visible) win.conceal()

    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "uq-edge"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    // Respect the bar's reserved space (and take none): the bar's corners stay the bar's. A
    // standing slice runs the full height instead: the fullscreen window has hidden the bar.
    exclusionMode: win.peekStyle && win.standing ? ExclusionMode.Ignore : ExclusionMode.Normal
    exclusiveZone: 0
    anchors {
        top: true
        bottom: true
        left: win.left
        right: !win.left
    }
    margins {
        top: win.span ? win.span.top : 0
        bottom: win.span ? win.span.bottom : 0
    }
    implicitWidth: win.stripWidth + win.iconSize + win.titleMax + Theme.fontSize * 4 + win.pad * 6

    // Input only on the strip, plus the tab, the window's edge or the slice while it is out.
    mask: Region {
        item: strip
        Region { item: tabHit }
        Region { item: sliverHit }
        Region { item: peek }
    }

    function conceal() {
        win.revealed = false;
        win.stepRef = "";
        win.wheelAcc = 0;
        hideTimer.stop();
    }

    function step() {
        var n = win.target;
        if (stepCooldown.running || !win.edge.go(n))
            return;
        win.stepRef = n.address;
        stepCooldown.restart();
        stepRefTimer.restart();
    }

    Timer {
        id: hideTimer
        interval: 350
        onTriggered: win.conceal()
    }
    Timer {
        id: stepCooldown
        interval: 140
    }
    Timer {
        id: stepRefTimer
        interval: 1200
        onTriggered: win.stepRef = ""
    }

    // Where the pointer reaches the edge (always there, never drawn).
    Item {
        id: strip
        width: win.stripWidth
        height: parent.height
        x: win.left ? 0 : parent.width - width
    }

    // Tab style, while out: the near edge of the neighbour's frame, as if the window sat just
    // past the edge of the screen, drawn as Hyprland draws window frames (WindowLook) at the
    // neighbour's own top and height.
    Rectangle {
        id: sliver
        visible: !win.peekStyle
        readonly property bool hovered: win.revealed && area.containsMouse && !tab.hovered
            && area.mouseY >= y && area.mouseY < y + height
            && (win.left ? area.mouseX < win.sliverWidth : area.mouseX >= win.width - win.sliverWidth)
        y: win.frameTop
        height: win.frameBottom - win.frameTop
        // The far side (and far corners) stay off-screen.
        width: win.sliverWidth + radius * 2
        x: win.left ? (win.revealed ? win.sliverWidth - width : -width)
                    : (win.revealed ? parent.width - win.sliverWidth : parent.width)
        radius: WindowLook.frameRadius
        color: hovered ? Theme.overlay : Theme.surface
        Behavior on color { ColorAnimation { duration: Motion.fast } }
        border.color: hovered || tab.hovered ? WindowLook.activeBorder : WindowLook.inactiveBorder
        border.width: WindowLook.border
        Behavior on x {
            enabled: !Settings.reduceMotion
            NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
        }
    }
    // The window edge's input area while it is out.
    Item {
        id: sliverHit
        x: win.left ? 0 : parent.width - width
        y: sliver.y
        width: win.revealed && !win.peekStyle ? win.sliverWidth : 0
        height: win.revealed && !win.peekStyle ? sliver.height : 0
    }

    // The tab's input area: the tab's box while it is out, nothing while hidden.
    Item {
        id: tabHit
        x: win.left ? 0 : parent.width - width
        y: tab.y
        width: win.revealed && !win.peekStyle ? tab.width - tab.radius : 0
        height: win.revealed && !win.peekStyle ? tab.height : 0
    }

    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton
        onEntered: {
            hideTimer.stop();
            if (!win.revealed) {
                win.tabY = Edges.tabTop(area.mouseY, tab.height, area.height);
                win.revealed = true;
                win.edge.refresh();
            }
        }
        onExited: hideTimer.restart()
        onClicked: win.step()
        onWheel: wheel => {
            var dy = wheel.angleDelta.y, dx = wheel.angleDelta.x;
            var r = Edges.wheelSteps(win.wheelAcc, Math.abs(dy) >= Math.abs(dx) ? dy : dx);
            win.wheelAcc = r.acc;
            if (r.steps > 0)
                win.step();
            wheel.accepted = true;
        }
    }

    // Peek style: a slice of the neighbour window, its near edge showing and the rest off-screen,
    // as the scrolling layout shows a column beside the one in view: the gap, then the window's
    // rounded corners and border. The whole slice takes the pointer; the gap is the desktop's
    // background colour, as between columns.
    Rectangle {
        id: peek
        readonly property bool hovered: win.peekShown && area.containsMouse
            && (win.left ? area.mouseX < peek.width : area.mouseX >= peek.x)
        // While the screen is shared, no window content: the app icon on the surface colour.
        readonly property bool showContent: !win.sharing && shot.hasContent

        visible: win.peekStyle
        color: Theme.bg
        width: win.peekShown ? win.peekWidth : 0
        height: parent.height
        x: win.left ? 0 : parent.width - width
        clip: true
        Accessible.role: Accessible.Button
        Accessible.name: "Go to " + win.targetLabel

        // The window frame, sliding in from the edge; its far side (and far corners) stay
        // off-screen, past the slice.
        ClippingRectangle {
            id: frame
            // The gap between columns, as Hyprland leaves it.
            readonly property int gap: WindowLook.gapsIn
            width: win.peekWidth - gap + radius * 2
            y: win.frameTop
            height: win.frameBottom - win.frameTop
            x: win.left ? (win.peekShown ? -radius * 2 : -win.peekWidth)
                        : (win.peekShown ? gap : win.peekWidth)
            radius: WindowLook.frameRadius
            color: Theme.surface
            border.color: peek.hovered ? WindowLook.activeBorder : WindowLook.inactiveBorder
            border.width: WindowLook.border
            contentUnderBorder: true

            Behavior on x {
                enabled: !Settings.reduceMotion
                NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
            }

            readonly property OwnShot own: OwnShot { window: shot.captureSource ? win.targetToplevel : null }
            ScreencopyView {
                id: shot
                readonly property bool closing: win.target !== null && Bridge.closing === win.target.address
                captureSource: win.peekShown && !win.sharing && !closing && win.targetToplevel ? win.targetToplevel.wayland : null
                // Live while pointed at; otherwise the frame taken when it came out.
                live: peek.hovered
                visible: peek.showContent
                height: frame.height
                width: sourceSize.height > 0 ? height * sourceSize.width / sourceSize.height : frame.width
                // The near edge: the right part of the window on the left, the left part of the
                // window on the right.
                x: win.left ? frame.width - width : 0
            }
            IconImage {
                visible: !peek.showContent
                anchors.verticalCenter: parent.verticalCenter
                x: win.left ? frame.width - frame.radius * 2 - width - win.pad : win.pad + frame.radius
                implicitSize: win.iconSize
                source: win.iconFor(win.target ? win.target.cls : "")
            }
        }
    }

    Rectangle {
        id: tab
        visible: !win.peekStyle
        readonly property bool hovered: win.revealed && area.containsMouse
            && area.mouseY >= tab.y && area.mouseY < tab.y + tab.height
            && (win.left ? area.mouseX < tab.x + tab.width : area.mouseX >= tab.x)
        readonly property bool showTitle: win.edge.showTitles && !win.sharing && title.text !== ""

        y: win.tabY
        height: win.iconSize + win.pad * 2
        // The edge-side corners sit off-screen, so the tab looks attached to the edge.
        width: row.implicitWidth + win.pad * 2 + radius + win.stripWidth
        radius: Theme.radius
        x: win.left ? (win.revealed ? -radius : -width) : (win.revealed ? parent.width - width + radius : parent.width)
        color: hovered ? Theme.accent : Theme.surface
        Behavior on color { ColorAnimation { duration: Motion.fast } }
        border.color: hovered ? Theme.accent : Theme.border
        border.width: Theme.borderWidth
        Accessible.role: Accessible.Button
        Accessible.name: "Go to " + win.targetLabel

        Behavior on x {
            enabled: !Settings.reduceMotion
            NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
        }
        Behavior on width {
            enabled: !Settings.reduceMotion
            NumberAnimation { duration: Motion.base; easing.type: Motion.easing }
        }

        Row {
            id: row
            anchors.verticalCenter: parent.verticalCenter
            x: win.left ? tab.radius + win.stripWidth + win.pad : win.pad
            spacing: win.pad
            layoutDirection: win.left ? Qt.LeftToRight : Qt.RightToLeft

            IconImage {
                anchors.verticalCenter: parent.verticalCenter
                implicitSize: win.iconSize
                backer.sourceSize.width: win.iconSize * (win.display ? win.display.devicePixelRatio : 1)
                backer.sourceSize.height: win.iconSize * (win.display ? win.display.devicePixelRatio : 1)
                source: win.iconFor(win.target ? win.target.cls : "")
            }
            // Another workspace's window: its workspace number.
            UqText {
                anchors.verticalCenter: parent.verticalCenter
                visible: !!win.target && win.target.workspace > 0
                text: win.target ? String(win.target.workspace) : ""
                font.bold: true
                color: tab.hovered ? Theme.accentText : Theme.textMuted
            }
            UqText {
                id: title
                anchors.verticalCenter: parent.verticalCenter
                visible: tab.showTitle
                width: Math.min(implicitWidth, win.titleMax)
                elide: Text.ElideRight
                text: win.target ? (win.target.title || win.target.cls) : ""
                color: tab.hovered ? Theme.accentText : Theme.text
            }
        }
    }

    function iconFor(cls) {
        if (cls === "")
            return Quickshell.iconPath("application-x-executable", true);
        var d = DesktopEntries.heuristicLookup(cls);
        var name = d && d.icon ? d.icon : cls.toLowerCase();
        return Quickshell.iconPath(name, true) || Quickshell.iconPath("application-x-executable", true);
    }
}
