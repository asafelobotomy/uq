import QtQuick
import QtTest
import "../../shell/logic/launcher.js" as L
import "../../shell/logic/rank.js" as Rank

// A typed path in look=see>do_: its rows lead, and Tab fills the field in from them.
TestCase {
    name: "LauncherPaths"

    function rows(titles, score) {
        return { provider: "files:path", provider_name: "Go to", generation: 1,
                 items: titles.map(function (t, i) { return { id: "/h/" + i, title: t, score: i === 0 ? score : 0.7 }; }) };
    }

    function test_existing_path_is_the_top_hit() {
        var apps = [{ id: "docs", name: "Documents", score: 1.0, kind: "exact" }];
        var m = Rank.merge(apps, { p: rows(["~/Documents/", "~/Documents/a.txt"], 1) }, 1);
        compare(m.topHit.provider, "files:path");
        compare(m.topHit.item.title, "~/Documents/");
        // Only a completion: the app's exact name still leads.
        compare(Rank.merge(apps, { p: rows(["~/Documents/"], 0.8) }, 1).topHit.provider, "apps");
    }

    function test_path_rows_sit_above_the_other_groups() {
        var g = function (id) { return { provider: id, provider_name: id, generation: 1, items: [{ id: id, score: 0.5 }] }; };
        var m = Rank.merge([], { a: g("files:folders"), b: g("settings"), p: rows(["~/a/"], 0.8), w: g("web") }, 1);
        compare(m.groups.map(function (x) { return x.provider; }), ["web", "files:path", "settings", "files:folders"]);
    }

    function test_tab_fills_in_the_chosen_row() {
        var s = L.sections(Rank.merge([], { p: rows(["~/Docs/", "~/Documents/", "~/Doc.txt"], 0.8) }, 1));
        // The top hit is the first row; the others follow in their group.
        compare(L.pathCompletion(s, { group: 0, index: 0 }, "~/Doc"), "~/Docs/");
        compare(L.pathCompletion(s, { group: 1, index: 0 }, "~/Doc"), "~/Documents/");
        compare(L.pathCompletion(s, { group: 1, index: 1 }, "~/Doc"), "~/Doc.txt");
        // Nothing chosen, or a row of another group: the first path row.
        compare(L.pathCompletion(s, { group: -1, index: -1 }, "~/Doc"), "~/Docs/");
    }

    function test_tab_on_a_folder_steps_into_it() {
        var s = L.sections(Rank.merge([], { p: rows(["~/Documents/", "~/Documents/Taxes/", "~/Documents/cv.odt"], 1) }, 1));
        compare(L.pathCompletion(s, { group: 0, index: 0 }, "~/Documents/"), "~/Documents/Taxes/");
        compare(L.pathCompletion(s, { group: 0, index: 0 }, " ~/Documents/ "), "~/Documents/Taxes/");
        // An empty folder: nothing to step into, the text stays.
        var lone = L.sections(Rank.merge([], { p: rows(["~/Empty/"], 1) }, 1));
        compare(L.pathCompletion(lone, { group: 0, index: 0 }, "~/Empty/"), "~/Empty/");
    }

    function test_no_path_rows_leaves_tab_alone() {
        var s = L.sections(Rank.merge([{ id: "x", name: "X", score: 0.5, kind: "fuzzy" }], {}, 1));
        compare(L.pathCompletion(s, { group: 0, index: 0 }, "x"), null);
        compare(L.pathCompletion([], null, ""), null);
        compare(L.pathCompletion(null, null, undefined), null);
    }

    function test_a_path_row_opens_through_activate() {
        var a = L.activation("files:path", { id: "/home/u/Documents", title: "~/Documents/" });
        compare(JSON.stringify(a.args), JSON.stringify(["files:path", "/home/u/Documents", ""]));
        verify(a.close);
    }
}
