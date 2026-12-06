import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import "../../core"

// The media icon's dropdown: what is playing (title, artist, the app), and previous, play or
// pause, next. Track and app names are untrusted: they only reach UqText.
ColumnLayout {
    id: media

    // An MprisPlayer, or null once the player has gone.
    property var player: null
    readonly property bool playing: player !== null && player.isPlaying
    readonly property string title: player ? String(player.trackTitle || "") : ""
    readonly property string artist: player ? String(player.trackArtist || "") : ""
    readonly property string app: player ? String(player.identity || "") : ""

    spacing: Theme.gapIn
    width: Theme.fontSize * 22

    UqText {
        Layout.fillWidth: true
        text: media.title !== "" ? media.title : (media.player ? "Nothing playing" : "No player open")
        baseBold: true
        maximumLineCount: 2
        wrapMode: Text.Wrap
    }
    UqText {
        visible: text !== ""
        Layout.fillWidth: true
        text: [media.artist, media.app].filter(function (s) { return s !== ""; }).join(" · ")
        color: Theme.textMuted
        maximumLineCount: 1
    }

    component Btn: UqPick {
        id: b
        property string icon: ""
        property string label: ""
        property bool can: true
        signal pressed()

        Layout.fillWidth: true
        implicitHeight: 32
        hovered: bMouse.containsMouse
        usable: can
        rest: Theme.surfaceAlt
        opacity: can ? 1 : 0.4
        activeFocusOnTab: can
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: if (can) pressed()
        Keys.onSpacePressed: if (can) pressed()
        Keys.onReturnPressed: if (can) pressed()

        IconImage {
            anchors.centerIn: parent
            implicitSize: 18
            source: Quickshell.iconPath(b.icon, true)
        }
        MouseArea {
            id: bMouse
            anchors.fill: parent
            hoverEnabled: true
            enabled: b.can
            onClicked: b.pressed()
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        spacing: Theme.gapIn
        Btn {
            icon: "media-skip-backward-symbolic"
            label: "Previous track"
            can: !!media.player && media.player.canGoPrevious
            onPressed: media.player.previous()
        }
        Btn {
            id: toggleBtn
            objectName: "mediaToggle"
            icon: media.playing ? "media-playback-pause-symbolic" : "media-playback-start-symbolic"
            label: media.playing ? "Pause" : "Play"
            can: !!media.player && media.player.canTogglePlaying
            onPressed: media.player.togglePlaying()
        }
        Btn {
            icon: "media-skip-forward-symbolic"
            label: "Next track"
            can: !!media.player && media.player.canGoNext
            onPressed: media.player.next()
        }
    }

    // The keyboard starts on Play/Pause, so Space or Enter plays or pauses at once.
    Component.onCompleted: Qt.callLater(function () { toggleBtn.forceActiveFocus(); })
}
