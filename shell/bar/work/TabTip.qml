import QtQuick
import Quickshell
import "../../core"
import "../../overview"
import "../../logic/shellprefs.js" as ShellPrefs

// What shows under a tab while the pointer rests on it: a picture of its window with its title.
// The focused window is on screen already, so it gets none; at icon size its title still shows.
// An open menu of the island hides it.
// With pictures off (or the screen being shared) only an icon-size tab says its title.
Item {
    id: tip

    // WorkIsland.qml, and the tab this belongs to.
    property var root
    required property var tab
    property bool hovered: false

    readonly property var win: tab.win
    readonly property bool pictured: !win.focused && !Bridge.sharing
        && ShellPrefs.windowPictures(Settings.values && Settings.values.shell)
    readonly property bool wanted: tab.name !== "" && !root.menuOpen && (pictured || tab.tier === "icon")
    property bool shown: false
    onHoveredChanged: if (!hovered) shown = false
    onWantedChanged: if (!wanted) shown = false

    Timer {
        // A picture waits longer than a title, so running along the bar doesn't flash them.
        interval: tip.pictured ? 500 : 350
        running: tip.hovered && tip.wanted && tip.root.dragIndex < 0
        onTriggered: tip.shown = true
    }
    // A click goes to the window: the picture has done its work.
    Connections {
        target: tip.root
        function onDragIndexChanged() { if (tip.root.dragIndex >= 0) tip.shown = false; }
    }

    Loader {
        active: tip.shown
        sourceComponent: PopupWindow {
            id: popup
            readonly property real aspect: tip.win.w > 0 && tip.win.h > 0 ? tip.win.w / tip.win.h : 1.6
            readonly property real picH: Math.round(Math.min(Theme.fontSize * 14, Theme.fontSize * 24 / aspect))
            readonly property real picW: Math.round(picH * aspect)
            anchor.item: tip.tab
            anchor.edges: Edges.Bottom
            anchor.gravity: Edges.Bottom
            implicitWidth: Math.max(tip.pictured ? picW : 0, Math.min(tipText.implicitWidth, tip.pictured ? picW : 320)) + Theme.gapIn * 2
            implicitHeight: (tip.pictured ? picH + Theme.gapIn : 0) + tipText.implicitHeight + Theme.gapIn * 2
            color: "transparent"
            visible: true
            Rectangle {
                anchors.fill: parent
                color: Theme.surface
                radius: Theme.radius
                border.color: Theme.border
                border.width: Theme.borderWidth
                Loader {
                    active: tip.pictured
                    x: Theme.gapIn
                    y: Theme.gapIn
                    width: popup.picW
                    height: popup.picH
                    sourceComponent: WindowShot {
                        toplevel: WindowList.toplevel(tip.win.address)
                        icon: WindowList.iconFor(tip.win.cls)
                        aspect: popup.aspect
                        live: true
                    }
                }
                UqText {
                    id: tipText
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Theme.gapIn
                    anchors.horizontalCenter: parent.horizontalCenter
                    horizontalAlignment: Text.AlignHCenter
                    width: Math.min(implicitWidth, parent.width - Theme.gapIn * 2)
                    text: tip.tab.name + (tip.win.minimised ? " (minimised)" : "")
                }
            }
        }
    }
}
