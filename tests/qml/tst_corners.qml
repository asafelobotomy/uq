import QtQuick
import QtTest
import "../../shell/logic/corners.js" as C
import "../../shell/logic/locknotes.js" as L
import "../../shell/logic/shellprefs.js" as Prefs

TestCase {
    name: "corners"

    function test_only_corners_that_do_something() {
        compare(C.active(null), []);
        compare(C.active({ top_left: "none", bottom_right: "lock" }), [{ corner: "bottom_right", action: "lock" }]);
    }
    function test_an_app_that_fills_the_screen() {
        var ws = { id: 2 };
        verify(C.filled([{ workspace: ws, fullscreen: 2 }], 2));
        verify(C.filled([{ workspace: ws, fullscreen: 3 }], 2));
        verify(!C.filled([{ workspace: ws, fullscreen: 1 }], 2));
        verify(!C.filled([{ workspace: ws, fullscreen: 2 }], 1));
        verify(!C.filled([null, {}], 1));
        verify(!C.filled(undefined, 1));
    }
    function test_counts_hold_names_and_numbers_only() {
        var c = L.counted(L.counted(L.counted([], "Mail"), "Chat"), "Mail");
        compare(c, [{ app: "Mail", n: 2 }, { app: "Chat", n: 1 }]);
        compare(L.counted([], "")[0].app, "Other");
        compare(L.counted([], new Array(100).join("a"))[0].app.length, 40);
        compare(L.read(JSON.stringify(c)), c);
        compare(L.read("nonsense"), []);
        compare(L.read('[{"app":3,"n":1},{"app":"x","n":-1},{"app":"y","n":5000}]'), [{ app: "y", n: 999 }]);
    }
    function test_the_lock_reads_its_own_group() {
        var t = "[settings.shell]\nclock_24h = false\nmedia = true\n[settings.lockscreen]\nmedia = true # yes\nbattery = false\n";
        compare(Prefs.lockExtras(t), { media: true, battery: false, notifications: false });
        compare(Prefs.lockExtras(""), { media: false, battery: false, notifications: false });
        compare(Prefs.clock24FromState(t), false);
        compare(Prefs.fromState(t, "shell", "nothing"), "");
    }
}
