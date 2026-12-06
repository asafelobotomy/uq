pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import "core"
import "logic/lock.js" as L

// uq-lock: a Quickshell config of its own (uq-lock.service), so killing uq-shell never touches the
// lock. It owns the WlSessionLock and the PAM contexts, exposes no IPC, and exits 0 only after a
// successful unlock (the unit doesn't restart exit 0; any other exit or a kill is restarted, and
// Hyprland keeps the session locked meanwhile).
// core/ and logic/ are symlinks to ../shell/core and ../shell/logic: Quickshell refuses imports
// from outside the config directory (`import "../shell/core"` resolves to qs-blackhole).
ShellRoot {
    id: root

    Component.onCompleted: Quickshell.watchFiles = false

    // Set only by a successful unlock: every other end of the lock is a lost lock (lock.js
    // lockLost) and makes uq-lock exit with L.LOST_EXIT, so the unit starts it again.
    property bool unlockedByUs: false

    function lose(why) {
        console.warn("uq[LOCK-001] uq-lock: " + why + "; starting over to lock again");
        Qt.exit(L.LOST_EXIT);
    }

    ThemeIo {
        bridged: false
    }

    Auth {
        id: authority
        onUnlocked: {
            root.unlockedByUs = true;
            lock.locked = false;
            // One event-loop turn so the unlock request reaches the compositor before exiting.
            quitTimer.start();
        }
    }

    Timer {
        id: quitTimer
        interval: 250
        onTriggered: Qt.quit()
    }

    // The compositor never confirmed the lock (a request left pending): start over.
    Timer {
        interval: L.SECURE_TIMEOUT_MS
        running: !lock.secure && !root.unlockedByUs
        onTriggered: root.lose("the compositor didn't confirm the lock")
    }

    WlSessionLock {
        id: lock
        locked: true
        // The compositor denied the lock or another locker superseded it (Quickshell then drops
        // the lock itself). Staying up would leave uq-lock.service active with no lock.
        onLockedChanged: {
            if (L.lockLost(locked, root.unlockedByUs))
                root.lose("the compositor ended the lock");
        }
        onSecureChanged: {
            if (secure)
                Quickshell.execDetached(["qs", "ipc", "-p", L.siblingShellDir(Quickshell.shellDir),
                                         "call", "uq", "lockSecure"]);
        }
        surface: LockSurface {
            auth: authority
        }
    }
}
