import QtQuick
import QtQuick.Effects
import Quickshell.Wayland
import Quickshell.Widgets
import "../core"
import "../logic/shellprefs.js" as ShellPrefs

// A picture of a window, with its app's icon until there is one. The picture is a still, copied
// small the moment it is taken so the window's full-size frame is let go at once; `live` follows
// the window instead. Pictures turned off (shell.window_pictures) or the screen being shared
// leave the icon, and nothing is asked of Hyprland.
//
// A Qt window that changes size while hidden can come out cut off: Hyprland 0.57 keeps the size of
// its last frame and leaves the rest of the picture clear. Then the icon is shown instead: a spot
// near the bottom right corner, the first part a cut takes, masks the picture and the icon.
Item {
    id: shot

    // The window: its HyprlandToplevel, its app's icon and its size.
    property var toplevel: null
    property string icon: ""
    property real aspect: 1.6
    property bool live: false
    // false: not yet (the switcher waits a moment, so a quick Alt+Tab takes no pictures).
    property bool wanted: true
    property real iconSize: Math.min(Math.round(Theme.fontSize * 4), height * 0.6, width * 0.6)

    readonly property bool allowed: wanted && !Bridge.sharing && toplevel !== null
        && ShellPrefs.windowPictures(Settings.values && Settings.values.shell)
    // The still is there to show.
    property bool taken: false
    property bool turn: false
    readonly property bool shows: allowed && (taken || (live && view.hasContent))
    // Wide enough to look sharp on the biggest card without keeping the window's own size.
    readonly property int keepW: aspect >= 1 ? 960 : Math.round(960 * aspect)

    onAllowedChanged: ask()
    Component.onCompleted: ask()
    Component.onDestruction: ShotQueue.done(shot)

    function ask() {
        if (shot.allowed) {
            ShotQueue.ask(shot);
        } else {
            shot.taken = false;
            shot.finish();
        }
    }
    // ShotQueue's call: it is this window's turn.
    function take() {
        shot.turn = true;
        giveUp.restart();
        if (view.hasContent)
            shot.copy();
    }
    // Copy the frame that has arrived. A ShaderEffectSource also reports the empty update it makes
    // when it is created, so only one asked for here counts.
    property bool copying: false
    function copy() {
        shot.copying = true;
        still.scheduleUpdate();
    }
    function finish() {
        giveUp.stop();
        shot.copying = false;
        shot.turn = false;
        ShotQueue.done(shot);
    }

    // A window slow to answer (closing, not drawn yet, a busy computer) lets the next ones go
    // ahead; its picture is still taken if it comes.
    Timer {
        id: giveUp
        interval: 1500
        onTriggered: ShotQueue.done(shot)
    }

    ScreencopyView {
        id: view
        width: shot.keepW
        height: Math.max(1, Math.round(shot.keepW / shot.aspect))
        captureSource: shot.allowed && (shot.turn || shot.live) && shot.toplevel ? shot.toplevel.wayland : null
        live: shot.live
        onHasContentChanged: if (hasContent && shot.turn) shot.copy()
    }
    readonly property OwnShot own: OwnShot { source: view.captureSource }
    ShaderEffectSource {
        id: still
        anchors.fill: parent
        // Always there, or it would never draw the first one: it is clear until then.
        visible: shot.allowed
        sourceItem: view
        hideSource: true
        textureSize: Qt.size(view.width, view.height)
        mipmap: true
        smooth: true
        live: shot.live && view.hasContent
        onScheduledUpdateCompleted: {
            if (!shot.copying)
                return;
            shot.taken = true;
            shot.finish();
        }
    }
    // That spot. Drawn as one pixel under the picture, since an invisible one is never updated. It
    // also keeps `still` itself from being drawn.
    ShaderEffectSource {
        id: spot
        width: 1
        height: 1
        visible: shot.allowed
        sourceItem: still
        hideSource: true
        sourceRect: Qt.rect(still.width * 0.94, still.height * 0.94, 1, 1)
        textureSize: Qt.size(1, 1)
    }
    component Masked: MultiEffect {
        visible: shot.shows
        maskEnabled: true
        maskSource: spot
        // Anything a window drew counts, also a see-through terminal.
        maskThresholdMin: 0.02
        maskSpreadAtMin: 0
    }
    Masked {
        objectName: "picture"
        anchors.fill: parent
        source: still
    }
    Masked {
        objectName: "cutOff"
        anchors.fill: icon
        source: icon
        maskInverted: true
    }
    IconImage {
        id: icon
        anchors.centerIn: parent
        visible: !shot.shows
        implicitSize: shot.iconSize
        source: shot.icon
    }
}
