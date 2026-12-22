import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "core"
import "auth"
import "logic/lock.js" as L
import "logic/shellprefs.js" as Prefs

// One lock surface per screen, laid out like the login screen (greeter/Greeter.qml): the login
// wallpaper (or uQ's backdrop), the clock at the top, and a card in the middle with the avatar,
// user name, password field, the PAM message and a fingerprint hint. All text is plain (UqText /
// UqInput). The backdrop, card, clock, avatar, field and messages are the shared auth/ components
// (auth/ is a symlink to ../shell/auth, like core/ and logic/).
WlSessionLockSurface {
    id: surface

    required property var auth

    readonly property string userName: Quickshell.env("USER") || ""
    readonly property string home: Quickshell.env("HOME") || ""
    readonly property string accountsIconPath: userName !== "" ? "/var/lib/AccountsService/icons/" + userName : ""
    property bool accountsIconExists: false
    property bool faceExists: false
    readonly property var avatar: L.avatarSource(accountsIconExists ? accountsIconPath : "", faceExists,
                                                 home, userName)

    color: Theme.bg

    // Existence checks only: the bytes are never shown from here (Image reads the file itself).
    FileView {
        path: surface.accountsIconPath
        printErrors: false
        onLoaded: surface.accountsIconExists = true
        onLoadFailed: surface.accountsIconExists = false
    }
    FileView {
        path: surface.home !== "" ? surface.home + "/.face" : ""
        printErrors: false
        onLoaded: surface.faceExists = true
        onLoadFailed: surface.faceExists = false
    }

    // The desktop's 12 or 24-hour choice and what this screen may show, read from uqd's saved settings.
    property bool clock24: true
    property var extras: Prefs.lockExtras("")
    FileView {
        path: Theme.uqDir + "/state.toml"
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            surface.clock24 = Prefs.clock24FromState(text());
            surface.extras = Prefs.lockExtras(text());
        }
        onLoadFailed: surface.clock24 = true
    }

    SystemClock {
        id: clock
        precision: SystemClock.Minutes
    }

    AuthBackdrop {
        anchors.fill: parent
        source: "file://" + L.WALLPAPER_PATH
    }

    Clock {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Math.max(Theme.gapOut * 2, parent.height * 0.08)
        date: clock.date
        h24: surface.clock24
    }

    AuthCard {
        id: card
        anchors.centerIn: parent
        // Up just far enough to clear the on-screen keyboard while it is open.
        anchors.verticalCenterOffset: keys.open
            ? Math.min(0, keys.y - Theme.gapOut - (parent.height + height) / 2) : 0
        width: Math.min(380, parent.width - Theme.gapOut * 2)
        height: form.implicitHeight + Theme.gapOut * 4
    }

    Column {
        id: form
        anchors.centerIn: card
        width: card.width - Theme.gapOut * 4
        spacing: Theme.gapOut

        Avatar {
            id: avatarBox
            anchors.horizontalCenter: parent.horizontalCenter
            size: 72
            border.color: Theme.accent
            avatar: surface.avatar
            userName: surface.userName
        }

        UqText {
            anchors.horizontalCenter: parent.horizontalCenter
            text: surface.userName
            Accessible.role: Accessible.StaticText
            Accessible.name: "User " + text
        }

        PasswordField {
            id: field
            width: parent.width
            busy: surface.auth.busy
            // Cleared after each attempt; kept while an earlier attempt is still being checked.
            onAccepted: {
                if (surface.auth.submit(field.text))
                    field.clear();
            }
            // Esc stops a check that PAM has not answered yet (Auth.cancel); the field keeps focus.
            Keys.onEscapePressed: event => {
                event.accepted = surface.auth.cancel();
            }
            // Down (the controller's d-pad too) moves onto the on-screen keyboard.
            onKeyed: event => {
                if (event.key === Qt.Key_Down) {
                    keys.show(true);
                    event.accepted = true;
                }
            }
        }

        MessageView {
            width: parent.width
            message: surface.auth.message
        }

        MessageView {
            width: parent.width
            visible: surface.auth.fprintRunning
            label: "Fingerprint"
            message: surface.auth.fprintMessage
            fallback: "Or touch the fingerprint sensor"
        }
    }

    KeysButton {
        anchors.left: card.right
        anchors.leftMargin: Theme.gapOut
        anchors.bottom: card.bottom
        open: keys.open
        onActivated: keys.toggle()
    }

    // Out of the way of the on-screen keyboard, and only where there is room below the card.
    LockExtras {
        anchors.top: card.bottom
        anchors.topMargin: Theme.gapOut * 2
        anchors.horizontalCenter: parent.horizontalCenter
        width: card.width
        visible: !keys.open && y + height < parent.height
        media: surface.extras.media
        battery: surface.extras.battery
        notifications: surface.extras.notifications
        onUsed: field.forceActiveFocus()
    }

    AuthKeys {
        id: keys
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Math.max(Theme.gapOut * 2, parent.height * 0.06)
        anchors.horizontalCenter: parent.horizontalCenter
        // At most 640 wide and 30% of the screen high (five rows of keys half as tall as wide).
        width: Math.min(640, parent.width - Theme.gapOut * 2, parent.height * 0.3 * 2)
        height: implicitHeight
        fields: [field]
    }

    AuthPad {
        onOsk: verb => keys.padEvent(verb)
    }

    Component.onCompleted: field.forceActiveFocus()
}
