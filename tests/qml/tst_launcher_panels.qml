import QtQuick
import QtTest
import "../../shell/logic/calcpad.js" as CP
import "../../shell/logic/panels.js" as Panels
import "../../shell/logic/launcher.js" as L
import "../../shell/logic/rank.js" as Rank

// look=see>do_'s panels: the calculator's keys, the emoji grid's arrows, a path's steps.
TestCase {
    name: "LauncherPanels"

    function calcGroup(title) {
        return { provider: "calc", provider_name: "Calculator", generation: 1,
                 items: [{ id: "calc", title: title, subtitle: "2+2", score: 1 }] };
    }

    function test_maths_leads_even_over_an_app() {
        var apps = [{ id: "two", name: "2+2", score: 1.0, kind: "exact" }];
        var m = Rank.merge(apps, { c: calcGroup("4") }, 1);
        compare(m.topHit.provider, "calc");
        compare(Panels.kind(L.sections(m)[0].provider, "2+2"), "calc");
    }

    function test_typed_keys_light_the_pad() {
        compare(CP.keyFor("7", ""), "7");
        compare(CP.keyFor("*", ""), "*");
        compare(CP.keyFor("×", ""), "*");
        compare(CP.keyFor("/", ""), "/");
        compare(CP.keyFor("-", ""), "-");
        compare(CP.keyFor("(", ""), "(");
        compare(CP.keyFor("^", ""), "^");
        compare(CP.keyFor("=", ""), "equals");
        compare(CP.keyFor("", "Enter"), "equals");
        compare(CP.keyFor("\b", "Backspace"), "back");
        compare(CP.keyFor("q", ""), "");
        compare(CP.keyFor("", ""), "");
    }

    function test_finished_words_light_their_key() {
        compare(CP.wordKey("si", "sin"), "sin");
        compare(CP.wordKey("2+sqr", "2+sqrt"), "sqrt");
        compare(CP.wordKey("2", "2p"), "");
        compare(CP.wordKey("2p", "2pi"), "pi");
        compare(CP.wordKey("2+asi", "2+asin"), "");
        compare(CP.wordKey("log2", "log"), "");
        compare(CP.wordKey("10 mo", "10 mod"), "mod");
    }

    function test_a_click_types_at_the_cursor() {
        compare(JSON.stringify(CP.press("7", "=12", 3, "12")), JSON.stringify({ text: "=127", cursor: 4 }));
        compare(JSON.stringify(CP.press("+", "=12", 2, "12")), JSON.stringify({ text: "=1+2", cursor: 3 }));
        compare(JSON.stringify(CP.press("sqrt", "=", 1, "0")), JSON.stringify({ text: "=sqrt(", cursor: 6 }));
        // Typed without `=`: the panel adds it, so a lone number stays a sum.
        compare(JSON.stringify(CP.press("back", "2+", 2, "2")), JSON.stringify({ text: "=2", cursor: 2 }));
        compare(JSON.stringify(CP.press("clear", "2+2", 3, "4")), JSON.stringify({ text: "=", cursor: 1 }));
        compare(JSON.stringify(CP.press("equals", "=6*7", 4, "42")), JSON.stringify({ text: "=42", cursor: 3 }));
        compare(CP.press("back", "=", 0, ""), null);
        compare(CP.press("equals", "=", 1, ""), null);
        compare(CP.press("nope", "=", 1, ""), null);
        // Backspace right after `=` doesn't take the `=` away.
        compare(JSON.stringify(CP.press("back", "=5", 1, "5")), JSON.stringify({ text: "=5", cursor: 1 }));
    }

    function test_every_key_is_reachable() {
        var ids = {};
        [CP.SCI, CP.PAD].forEach(function (b) { b.forEach(function (r) { r.forEach(function (k) {
            verify(!ids[k.id], "unique " + k.id);
            ids[k.id] = true;
            verify(k.put !== undefined || k.act !== undefined, k.id + " does something");
        }); }); });
        compare(CP.PAD.length, 5);
        compare(CP.SCI.length, 5);
    }

    function test_sums_read_as_written() {
        compare(CP.pretty("=2*3/4-1"), "2×3÷4−1");
        compare(CP.pretty("1e-3+sqrt(2)*pi"), "1e-3+√(2)×π");
    }

    function test_panel_kinds() {
        compare(Panels.kind("calc", "2+2"), "calc");
        compare(Panels.kind("files:path", "~/x"), "path");
        compare(Panels.kind("web", "a.com"), "web");
        compare(Panels.kind("org.example.Emoji", ":smile"), "emoji");
        compare(Panels.kind("settings", "wifi"), "");
    }

    function test_emoji_grid_arrows() {
        var gs = [{ items: [1, 2, 3, 4, 5, 6, 7] }, { items: [8, 9] }];
        var at = function (g, i) { return { group: g, index: i }; };
        compare(JSON.stringify(Panels.moveGrid(at(0, 0), gs, "right", 3)), JSON.stringify(at(0, 1)));
        compare(JSON.stringify(Panels.moveGrid(at(0, 1), gs, "down", 3)), JSON.stringify(at(0, 4)));
        compare(JSON.stringify(Panels.moveGrid(at(0, 4), gs, "up", 3)), JSON.stringify(at(0, 1)));
        compare(JSON.stringify(Panels.moveGrid(at(0, 0), gs, "up", 3)), JSON.stringify(at(0, 0)));
        compare(JSON.stringify(Panels.moveGrid(at(0, 5), gs, "down", 3)), JSON.stringify(at(1, 0)));
        compare(JSON.stringify(Panels.moveGrid(at(1, 0), gs, "left", 3)), JSON.stringify(at(0, 6)));
        compare(JSON.stringify(Panels.moveGrid(at(1, 1), gs, "right", 3)), JSON.stringify(at(1, 1)));
        compare(Panels.columns(400, 44), 9);
        compare(Panels.arrow(Qt.Key_Left), "left");
        compare(Panels.arrow(Qt.Key_Down), "down");
        compare(Panels.arrow(Qt.Key_A), "");
    }

    function test_path_steps() {
        compare(JSON.stringify(Panels.crumbs("~/Documents/Taxes")),
                JSON.stringify([{ label: "~", path: "~/" }, { label: "Documents", path: "~/Documents/" },
                                { label: "Taxes", path: "~/Documents/Taxes/" }]));
        compare(Panels.crumbs("/etc/")[1].path, "/etc/");
        compare(Panels.crumbs("file:///tmp")[1].path, "/tmp/");
        compare(Panels.crumbs("firefox").length, 0);
    }

    function test_hints() {
        verify(Panels.hint("calc", null).indexOf("Enter copies") === 0);
        verify(Panels.hint("emoji", { title: "😀", subtitle: "grinning face" }).indexOf("grinning face   Arrows") === 0);
        verify(Panels.hint("path", null).indexOf("Tab completes") === 0);
        compare(Panels.hint("", null), "");
    }

    function test_the_pill_says_what_it_does() {
        compare(Panels.pillIcon("2+2", "calc"), "accessories-calculator");
        compare(Panels.pillIcon("> ls", ""), "utilities-terminal");
        compare(Panels.pillIcon(":smile", "org.x"), "face-smile");
        compare(Panels.pillIcon("~/Doc", "files:path"), "folder");
        compare(Panels.pillIcon("a.com", "web"), "web-browser");
        compare(Panels.pillIcon("fire", "apps"), "system-search");
    }
}
