import QtQuick
import QtTest
import "../../shell/logic/closebtn.js" as CloseBtn
import "../../shell/logic/shellprefs.js" as ShellPrefs

TestCase {
    name: "closebtn"

    readonly property var screen: ({ x: 0, y: 0 })

    function win(addr, pid, x, y, w, h, extra) {
        var o = { address: addr, pid: pid, workspace: { id: 1 }, at: [x, y], size: [w, h],
                  floating: true, hidden: false, mapped: true, fullscreen: 0, focusHistoryID: 1 };
        for (var k in (extra || {}))
            o[k] = extra[k];
        return CloseBtn.fromIpc(o);
    }

    function test_own_button() {
        var gtk = "7f00 r-xp 00000000 fd:01 123 /usr/lib/libgtk-4.so.1.1800.0\n";
        verify(CloseBtn.ownButton(gtk, "/usr/bin/nautilus", "org.gnome.Nautilus"));
        verify(CloseBtn.ownButton("/usr/lib/firefox/libxul.so", "/usr/lib/firefox/firefox", "firefox"));
        verify(CloseBtn.ownButton("", "/usr/lib/electron37/electron", "code"));
        verify(CloseBtn.ownButton("", "/opt/brave-bin/brave", "brave-browser"));
        verify(CloseBtn.ownButton("", "/usr/bin/telegram-desktop", "org.telegram.desktop"));
        // Hyprland's own boxes can't be closed, so they get no button either.
        verify(CloseBtn.ownButton("", "/usr/bin/hyprland-dialog", "hyprland-dialog"));
        verify(!CloseBtn.ownButton("", "/usr/bin/hyprland-welcome", "hyprland-welcome"));
        // Qt/KDE apps, terminals and uQ's own apps: Hyprland draws them no title bar.
        verify(!CloseBtn.ownButton("", "/usr/bin/dolphin", "org.kde.dolphin"));
        verify(!CloseBtn.ownButton("", "/usr/bin/kyko", "kyko"));
        verify(!CloseBtn.ownButton("", "/usr/bin/uq-settings", "uq-settings"));
    }

    function test_from_ipc() {
        compare(CloseBtn.fromIpc(null), null);
        compare(CloseBtn.fromIpc({ address: "nope", at: [0, 0], size: [1, 1] }), null);
        var w = win("0x10", 42, 100, 200, 600, 400);
        compare([w.address, w.pid, w.ws, w.x, w.y, w.w, w.h, w.floating], ["0x10", 42, 1, 100, 200, 600, 400, true]);
    }

    function test_buttons_for_floating_windows_without_their_own() {
        var wins = [win("0x10", 42, 100, 200, 600, 400),
                    win("0x11", 43, 800, 200, 600, 400),
                    win("0x12", 44, 0, 0, 900, 900, { floating: false })];
        var b = CloseBtn.buttons(wins, [1], screen, { 42: false, 43: true, 44: false });
        compare(b.length, 1);
        compare(b[0].address, "0x10");
        compare([b[0].x, b[0].y], [100 + 600 - CloseBtn.INSET - CloseBtn.SIZE, 200 + CloseBtn.INSET]);
        // Not known yet: none until the process is read.
        compare(CloseBtn.buttons(wins, [1], screen, {}).length, 0);
        // Another workspace, a tiny window, a hidden one.
        compare(CloseBtn.buttons(wins, [2], screen, { 42: false }).length, 0);
        compare(CloseBtn.buttons([win("0x13", 42, 0, 0, 80, 30)], [1], screen, { 42: false }).length, 0);
        compare(CloseBtn.buttons([win("0x13", 42, 0, 0, 800, 300, { hidden: true })], [1], screen, { 42: false }).length, 0);
    }

    function test_covered_and_fullscreen() {
        var back = win("0x10", 42, 100, 100, 600, 400, { focusHistoryID: 2 });
        var front = win("0x11", 43, 500, 50, 600, 400, { focusHistoryID: 0 });
        var b = CloseBtn.buttons([back, front], [1], screen, { 42: false, 43: false });
        compare(b.length, 1);
        compare(b[0].address, "0x11");
        var full = win("0x12", 44, 0, 0, 1920, 1080, { floating: false, fullscreen: 2 });
        compare(CloseBtn.buttons([back, full], [1], screen, { 42: false }).length, 0);
    }

    function test_screen_offset_and_hint() {
        var w = win("0x10", 42, 2020, 200, 600, 400);
        var b = CloseBtn.buttons([w], [1], { x: 1920, y: 0 }, { 42: false });
        compare(b[0].x, 2020 - 1920 + 600 - CloseBtn.INSET - CloseBtn.SIZE);
        var at = CloseBtn.hintAt(w, { x: 1920, y: 0 }, 200, 30);
        compare([at.x, at.y], [300, 385]);
        compare(CloseBtn.hintAt(null, screen, 1, 1), null);
    }

    function test_pref() {
        verify(ShellPrefs.closeButtons(null));
        verify(ShellPrefs.closeButtons({ close_buttons: "no" }));
        verify(!ShellPrefs.closeButtons({ close_buttons: false }));
    }
}
