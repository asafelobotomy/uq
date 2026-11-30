import QtQuick
import QtTest
import "../../shell/logic/tray.js" as T

TestCase {
    name: "tray"

    function test_nm_applet_is_always_hidden() {
        verify(T.hiddenInTray("nm-applet", { notifiBell: false }));
        verify(T.hiddenInTray("nm-applet", null));
    }
    function test_notifi_hidden_only_when_it_is_the_bell() {
        verify(T.hiddenInTray("org.notify.Panel", { notifiBell: true }));
        verify(!T.hiddenInTray("org.notify.Panel", { notifiBell: false }));
        verify(!T.hiddenInTray("org.notify.Panel", undefined));
    }
    function test_oysterav_hidden_only_with_a_security_island() {
        verify(T.hiddenInTray("io.github.asafelobotomy.OysterAV", { securityIcon: true }));
        verify(!T.hiddenInTray("io.github.asafelobotomy.OysterAV", { securityIcon: false }));
        verify(!T.hiddenInTray("io.github.asafelobotomy.OysterAV", null));
    }
    function test_other_items_stay() {
        verify(!T.hiddenInTray("Claude_status_icon_1", { notifiBell: true }));
        verify(!T.hiddenInTray("", { notifiBell: true }));
    }
    function test_find() {
        var items = [{ id: "a" }, null, { id: "org.notify.Panel", title: "noti-fi" }];
        compare(T.find(items, "org.notify.Panel").title, "noti-fi");
        compare(T.find(items, "zzz"), null);
        compare(T.find(null, "a"), null);
    }
    function test_notifi_bell() {
        verify(T.notifiBell("notifi", { id: "org.notify.Panel" }));
        verify(!T.notifiBell("builtin", { id: "org.notify.Panel" }));
        verify(!T.notifiBell("notifi", null));
    }

    function test_shown_items() {
        var items = [
            { id: "steam", status: 1 },
            { id: "nm-applet", status: 1 },
            { id: "quiet", status: T.PASSIVE },
            { id: "org.notify.Panel", status: 2 },
            null,
            { id: "discord", status: 2 }
        ];
        compare(T.shownItems(items, { notifiBell: true }).map(function (i) { return i.id; }),
                ["steam", "discord"]);
        compare(T.shownItems(items, { notifiBell: false }).map(function (i) { return i.id; }),
                ["steam", "org.notify.Panel", "discord"]);
        compare(T.shownItems(null, null), []);
    }

    function test_fit() {
        // Cells of 26 with 5 between: 4 fit in 119 px.
        compare(T.fit(3, 119, 26, 5), { shown: 3, more: 0 });
        compare(T.fit(4, 119, 26, 5), { shown: 4, more: 0 });
        // One more than fits: the last cell becomes "+2".
        compare(T.fit(5, 119, 26, 5), { shown: 3, more: 2 });
        // Icon size: only the "+N" button.
        compare(T.fit(3, 26, 26, 5), { shown: 0, more: 3 });
        compare(T.fit(0, 0, 26, 5), { shown: 0, more: 0 });
    }


    function test_menu_label() {
        compare(T.menuLabel("&Open Steam"), "Open Steam");
        compare(T.menuLabel("_Quit"), "Quit");
        compare(T.menuLabel("Save && quit"), "Save & quit");
        compare(T.menuLabel("my_file.txt"), "my_file.txt");
        compare(T.menuLabel("a__b"), "a_b");
        compare(T.menuLabel("Line one\n\tline two"), "Line one line two");
        compare(T.menuLabel("  padded  "), "padded");
        compare(T.menuLabel(null), "");
        compare(T.menuLabel(12), "");
        var long = T.menuLabel(new Array(200).join("x"));
        compare(long.length, 80);
        compare(long[79], "…");
        // Markup stays text: the row draws it as plain text.
        compare(T.menuLabel("<b>bold</b>"), "<b>bold</b>");
    }

    function test_menu_marks() {
        compare(T.menuMark(1, 2), "✓");
        compare(T.menuMark(2, 2), "●");
        compare(T.menuMark(1, 0), "");
        compare(T.menuMark(1, 1), "");
        compare(T.menuMark(0, 2), "");
        verify(T.menuHasMarks([{ buttonType: 0 }, { buttonType: 1 }]));
        verify(!T.menuHasMarks([{ buttonType: 0 }, null, { isSeparator: true, buttonType: 1 }]));
        verify(!T.menuHasMarks(null));
        verify(!T.menuHasMarks([]));
    }
}
