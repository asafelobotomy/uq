import QtQuick
import QtTest
import "../../shell/logic/appcontext.js" as C

TestCase {
    name: "appcontext"

    function kinds(rs) {
        return rs.map(function (r) { return r.kind; });
    }

    function test_open_comes_first_then_actions() {
        var rs = C.rows("fox", [{ id: "private", name: "New Private Window" }],
                        [{ id: "crumbs-clean", name: "Clean app data" }], [], true, null);
        compare(kinds(rs), ["open", "desktop", "integration", "separator", "favourite"]);
        compare(rs[0].text, "Open");
        compare(rs[1].text, "New Private Window");
        compare(rs[4].text, "Add to favourites");
    }

    function test_favourite_text_follows_the_pins() {
        var rs = C.rows("fox", [], [], ["a", "fox"], true, null);
        compare(rs[rs.length - 1].text, "Remove from favourites");
        compare(rs[rs.length - 1].on, true);
        // Settings not loaded yet: no favourite row, and so no separator either.
        compare(kinds(C.rows("fox", [], [], [], false, null)), ["open"]);
        // A full pin list can't take another, but the row still removes a pinned one.
        var full = [];
        for (var i = 0; i < 32; i++)
            full.push("app" + i);
        compare(kinds(C.rows("fox", [], [], full, true, null)), ["open"]);
        compare(kinds(C.rows("app3", [], [], full, true, null)), ["open", "separator", "favourite"]);
    }

    function test_uninstall_only_when_the_bridge_says_so() {
        compare(kinds(C.rows("x", [], [], [], true, { kind: "package", name: "x", removable: true })),
                ["open", "separator", "favourite", "uninstall"]);
        compare(kinds(C.rows("x", [], [], [], true, { kind: "package", name: "uq", removable: false })),
                ["open", "separator", "favourite"]);
        compare(kinds(C.rows("x", [], [], [], true, { kind: "none", removable: false })),
                ["open", "separator", "favourite"]);
        var fp = C.rows("x", [], [], [], false, { kind: "flatpak", name: "org.x.Y", removable: true });
        compare(kinds(fp), ["open", "separator", "uninstall"]);
        compare(fp[2].flatpak, true);
        compare(fp[2].text, "Uninstall…");
        // An app in one of uQ's boxes asks first too, like a Flatpak.
        var box = C.rows("x", [], [], [], false, { kind: "container", name: "uq-ubuntu-x.desktop", removable: true });
        compare(box[2].flatpak, true);
    }

    function test_desktop_actions_are_checked() {
        var got = C.desktopActions([{ id: "new-window", name: "New Window" },
                                    { id: "bad id", name: "x" }, { id: "y", name: "  " }, null,
                                    { id: "../z", name: "Z" }]);
        compare(got, [{ id: "new-window", name: "New Window" }]);
        compare(C.desktopActions(null), []);
        // A QML list arrives as an array-like.
        compare(C.desktopActions({ length: 1, 0: { id: "a", name: "A" } }), [{ id: "a", name: "A" }]);
        var many = [];
        for (var i = 0; i < 20; i++)
            many.push({ id: "a" + i, name: "A" + i });
        compare(C.desktopActions(many).length, C.MAX_DESKTOP_ACTIONS);
    }

    function test_calls() {
        compare(C.call({ kind: "open" }, "fox"), { call: "Launch", args: [{ desktop_id: "fox" }] });
        compare(C.call({ kind: "desktop", action: "private" }, "fox"),
                { call: "Launch", args: [{ desktop_id: "fox", desktop_action: "private" }] });
        compare(C.call({ kind: "uninstall" }, "fox"), { call: "Uninstall", args: ["fox"] });
        compare(C.call({ kind: "favourite" }, "fox"), null);
        compare(C.call({ kind: "open" }, ""), null);
        compare(C.call(null, "fox"), null);
    }

    function test_toggled_favourites() {
        compare(C.toggledFavourites(["a"], "b", true), ["a", "b"]);
        compare(C.toggledFavourites(["a", "b"], "a", true), ["b"]);
        compare(C.toggledFavourites(["a"], "b", false), null);
        compare(C.toggledFavourites(["a"], "class:foo", true), null);
    }

    function test_keyboard_skips_separators_and_wraps() {
        var rs = [{ kind: "open" }, { kind: "separator" }, { kind: "favourite" }];
        compare(C.nextRow(rs, 0, 1), 2);
        compare(C.nextRow(rs, 2, 1), 0);
        compare(C.nextRow(rs, 0, -1), 2);
        compare(C.nextRow([], 0, 1), -1);
    }

    function test_confirm_text() {
        compare(C.confirmText("GIMP"), "Uninstall GIMP? Its settings and files stay.");
        compare(C.confirmText(""), "Uninstall this app? Its settings and files stay.");
    }
}
