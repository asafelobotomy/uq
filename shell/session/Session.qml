pragma Singleton
import QtQuick
import Quickshell.Io
import "../core"
import "../logic/lock.js" as L

// The session's lock flow (spec §2.7). Bridge.locked (LockState from hyprland-lock-notify) is the
// truth; this only ever starts the lock (`Lock` starts uq-lock.service) and never unlocks.
// - lock(): SUPER+L, `qs ipc call uq lock`, logind's Lock signal and PrepareForSleep(true).
// - lockSecure(): uq-lock reports WlSessionLock.secure; a pending sleep then gets SleepLockReady
//   so the bridge drops its delay inhibitor. One that beats LockState(true) is remembered for
//   L.EARLY_SECURE_MS and counted once the lock lands (lock.js secureStep holds the rules).
// - Landing: L.LAND_CHECK_MS after each request, a session that still isn't locked gets
//   uq-lock.service restarted (it was running without a lock) or, failing that or when the unit
//   isn't running at all, hyprlock (lock.js landDecision), so the session is never left open.
// - Recovery: while locked, every 3 s, `systemctl --user is-active uq-lock.service`; when it isn't
//   active (the lock client died), start it again.
QtObject {
    id: root

    // --- public state ---
    property bool secure: false         // the lock reported secure since this lock began
    property bool sleepPending: false   // PrepareForSleep(true) waits for the lock to be secure

    // --- internals ---
    property bool starting: false       // a Lock call is in flight
    property real lockRequestedAt: -1   // when startUnit last asked for the lock (ms)
    property real earlySecureAt: -1     // a lockSecure that came before LockState(true) (ms)
    property bool checkStarted: false
    property int recoveryMs: 3000

    // Returns "ok", or "ignored" when already locked.
    function lock() {
        if (Bridge.locked)
            return "ignored";
        startUnit();
        return "ok";
    }

    // Only marks the lock secure (now, or once LockState(true) lands); it can't unlock anything.
    // Always "ok".
    function lockSecure() {
        step("secure");
        return "ok";
    }

    // Runs one secureStep event and acts on its result.
    function step(ev) {
        var r = L.secureStep({
            locked: Bridge.locked,
            secure: secure,
            sleepPending: sleepPending,
            earlySecureAt: earlySecureAt,
            lockRequestedAt: lockRequestedAt,
            starting: starting
        }, ev, Date.now());
        secure = r.secure;
        sleepPending = r.sleepPending;
        earlySecureAt = r.earlySecureAt;
        if (r.sleepReady)
            sleepReady();
        if (r.lock)
            lock();
    }

    function startUnit() {
        if (starting)
            return;
        starting = true;
        lockRequestedAt = Date.now();
        landChecks = 0;
        landTimer.restart();
        Bridge.call("Lock").then(function () {
            root.starting = false;
        }).catch(function (e) {
            root.starting = false;
            console.warn("uq[LOCK-001] Lock failed: " + e);
            root.checkLanded();
        });
    }

    function sleepReady() {
        Bridge.call("SleepLockReady").catch(function (e) {
            console.warn("uq[LOCK-001] SleepLockReady failed: " + e);
        });
    }

    function check() {
        if (!Bridge.locked || checkProc.running)
            return;
        checkStarted = false;
        checkProc.running = true;
    }

    function checked(unitActive) {
        if (unitActive)
            starting = false;
        if (L.recoveryDecision(Bridge.locked, unitActive, starting) === "start")
            startUnit();
    }

    property Connections bridgeConn: Connections {
        target: Bridge
        // The login sound, once per login: a restarted shell or bridge doesn't play it again.
        function onConnectedChanged() {
            if (Bridge.connected)
                Sounds.once("desktop-login");
        }
        function onLockedChanged() {
            root.step(Bridge.locked ? "locked" : "unlocked");
            Sounds.play(Bridge.locked ? "desktop-screen-lock" : "desktop-screen-unlock");
            if (Bridge.locked) {
                root.landTimer.stop();
                root.check();
            }
        }
        function onPrepareForSleep(sleeping) {
            root.step(sleeping ? "sleep" : "wake");
            if (!sleeping)
                Sounds.play("suspend-resume");
        }
        function onLockRequested() {
            root.lock();
        }
    }

    property Timer recoveryTimer: Timer {
        interval: root.recoveryMs
        repeat: true
        running: Bridge.locked
        onTriggered: root.check()
    }

    // Fixed argv, never a shell. Exit 0 = active.
    property Process checkProc: Process {
        command: ["systemctl", "--user", "is-active", "uq-lock.service"]
        onStarted: root.checkStarted = true
        onExited: function (code) {
            root.checked(code === 0);
        }
        onRunningChanged: {
            // A failed start (no systemctl) emits only runningChanged: treat the unit as not
            // active, since starting an active unit is harmless and an exposed session isn't.
            if (!running && !root.checkStarted)
                root.checked(false);
        }
    }

    // --- landing (lock.js landDecision) ---
    property bool landStarted: false
    property int landChecks: 0

    function checkLanded() {
        if (Bridge.locked || landProc.running)
            return;
        landStarted = false;
        landProc.running = true;
    }

    function landed(unitActive) {
        var d = L.landDecision(Bridge.locked, unitActive, landChecks);
        landChecks += 1;
        switch (d) {
        case "restart":
            console.warn("uq[LOCK-001] uq-lock.service is running without a lock; restarting it");
            if (!restartProc.running)
                restartProc.running = true;
            landTimer.restart();
            break;
        case "fallback":
            fallbackLock();
            break;
        }
    }

    // Fixed argv, never a shell.
    property Process restartProc: Process {
        command: ["systemctl", "--user", "restart", "--no-block", "uq-lock.service"]
    }

    property Timer landTimer: Timer {
        interval: L.LAND_CHECK_MS
        onTriggered: root.checkLanded()
    }

    // Fixed argv, never a shell. Exit 0 = active (running).
    property Process landProc: Process {
        command: ["systemctl", "--user", "is-active", "--quiet", "uq-lock.service"]
        onStarted: root.landStarted = true
        onExited: function (code) {
            root.landed(code === 0);
        }
        onRunningChanged: {
            if (!running && !root.landStarted)
                root.landed(false);
        }
    }

    property bool fallbackStarted: false

    function fallbackLock() {
        if (fallbackProc.running)
            return;
        console.warn("uq[LOCK-001] uq-lock.service isn't running; locking with hyprlock instead");
        fallbackStarted = false;
        fallbackProc.running = true;
    }

    // hyprlock (an optional dependency) as the last resort. Not installed: say so loudly, since
    // the screen is then not locked.
    property Process fallbackProc: Process {
        command: ["hyprlock"]
        onStarted: root.fallbackStarted = true
        onRunningChanged: {
            if (!running && !root.fallbackStarted) {
                console.warn("uq[LOCK-001] the screen is NOT locked: uq-lock.service isn't running and hyprlock isn't installed");
                if (!notLockedNote.running)
                    notLockedNote.running = true;
            }
        }
    }

    property Process notLockedNote: Process {
        command: ["notify-send", "--app-name=uQ", "--urgency=critical", "--icon=system-lock-screen",
                  "The screen didn't lock",
                  "uQ's lock screen isn't running. Run systemctl --user status uq-lock to see why (problem LOCK-001)."]
    }
}
