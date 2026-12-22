import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris
import Quickshell.Services.UPower
import "core"
import "logic/quick.js" as Q
import "logic/quickui.js" as U
import "logic/locknotes.js" as Notes

// What the lock screen shows besides the time and the password, each only when Settings says so
// (`lockscreen.*`): what is playing with its controls, the battery, and how many notifications
// each app has sent since the lock. Anyone can see and press these, so nothing here opens,
// reads out or changes anything else. Track and app names are untrusted: UqText only.
Column {
    id: extras

    property bool media: false
    property bool battery: false
    property bool notifications: false
    // A button was pressed: the password field takes the keyboard back.
    signal used()

    readonly property var player: media ? Q.mediaKeyPlayer(Mpris.players.values) : null
    readonly property var pack: battery ? U.laptopBattery(UPower.displayDevice, UPower.devices.values) : null
    property var counts: []

    spacing: Theme.gapOut

    FileView {
        path: extras.notifications ? Notes.path(Quickshell.env("XDG_RUNTIME_DIR")) : ""
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: extras.counts = Notes.read(text())
        onLoadFailed: extras.counts = []
    }

    component Card: Rectangle {
        radius: Theme.radius
        color: Theme.surface
        opacity: 0.94
        border.color: Theme.border
        border.width: Theme.borderWidth
        width: extras.width
    }

    Card {
        objectName: "lockMedia"
        visible: extras.player !== null
        height: track.implicitHeight + Theme.gapOut * 2
        Row {
            id: track
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn
            Column {
                width: parent.width - buttons.width - parent.spacing
                anchors.verticalCenter: parent.verticalCenter
                UqText {
                    width: parent.width
                    text: extras.player ? String(extras.player.trackTitle || "Nothing playing") : ""
                    baseBold: true
                }
                UqText {
                    width: parent.width
                    visible: text !== ""
                    text: extras.player ? String(extras.player.trackArtist || "") : ""
                    color: Theme.textMuted
                }
            }
            Row {
                id: buttons
                anchors.verticalCenter: parent.verticalCenter
                spacing: 2
                UqChip {
                    label: "⏮"
                    said: "Previous track"
                    usable: !!extras.player && extras.player.canGoPrevious
                    onActivated: { extras.player.previous(); extras.used(); }
                }
                UqChip {
                    label: extras.player && extras.player.isPlaying ? "⏸" : "▶"
                    said: extras.player && extras.player.isPlaying ? "Pause" : "Play"
                    usable: !!extras.player && extras.player.canTogglePlaying
                    onActivated: { extras.player.togglePlaying(); extras.used(); }
                }
                UqChip {
                    label: "⏭"
                    said: "Next track"
                    usable: !!extras.player && extras.player.canGoNext
                    onActivated: { extras.player.next(); extras.used(); }
                }
            }
        }
    }
    Card {
        objectName: "lockCounts"
        visible: extras.counts.length > 0
        height: list.implicitHeight + Theme.gapOut * 2
        Column {
            id: list
            anchors.fill: parent
            anchors.margins: Theme.gapOut
            spacing: Theme.gapIn
            Repeater {
                model: extras.counts
                delegate: Item {
                    required property var modelData
                    width: list.width
                    height: app.implicitHeight
                    UqText {
                        id: app
                        anchors.left: parent.left
                        anchors.right: n.left
                        anchors.rightMargin: Theme.gapIn
                        text: parent.modelData.app
                    }
                    UqText {
                        id: n
                        anchors.right: parent.right
                        text: parent.modelData.n + (parent.modelData.n === 1 ? " notification" : " notifications")
                        color: Theme.textMuted
                    }
                }
            }
        }
    }
    UqText {
        objectName: "lockBattery"
        visible: extras.pack !== null
        anchors.horizontalCenter: parent.horizontalCenter
        text: extras.pack ? "Battery " + Math.round(extras.pack.percentage * 100) + "%"
            + (UPower.onBattery ? "" : ", plugged in") : ""
        color: Theme.textMuted
    }
}
