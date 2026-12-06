pragma Singleton
import QtQuick

// Event sounds from the shell: `Sounds.play("audio-volume-change")`. The bridge plays the sound
// Settings › Sound › Sounds chose (or nothing: sounds off, the group off, the event off), so
// callers never check. A name played again within `gap` ms is skipped, so a held key or a burst
// of events makes one sound, not a stutter. Failures are quiet: a missing sound is never an error
// the person should see. Free of Quickshell so the core module loads under qmltestrunner.
QtObject {
    id: root

    /// The last time each name played (ms since the epoch).
    property var last: ({})

    function play(name, gap) {
        var now = Date.now();
        var wait = gap === undefined ? 150 : gap;
        if (root.last[name] !== undefined && now - root.last[name] < wait)
            return;
        var m = root.last;
        m[name] = now;
        root.last = m;
        Bridge.call("PlaySound", [name]).catch(function () {});
    }

    /// Once per login, however often the shell restarts (the login sound).
    function once(name) {
        Bridge.call("PlaySoundOnce", [name]).catch(function () {});
    }
}
