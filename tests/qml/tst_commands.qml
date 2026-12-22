import QtQuick
import QtTest
import "../../shell/logic/commands.js" as Commands
import "../../shell/logic/launcher.js" as L
import "../../shell/logic/clip.js" as Clip
import "../../shell/logic/rank.js" as Rank

TestCase {
    name: "commands"

    property var profiles: [{ id: "work", name: "Work", active: false },
                            { id: "game", name: "Game", active: true }]

    function ids(rows) { return rows.map(function (r) { return r.id; }); }

    function test_short_queries_offer_nothing() {
        compare(Commands.search("lo", profiles).length, 0);
        compare(Commands.search("", profiles).length, 0);
    }

    function test_power_commands_match_by_word_start() {
        compare(ids(Commands.search("loc", [])), ["power:lock"]);
        compare(ids(Commands.search("shut", [])), ["power:poweroff"]);
        compare(ids(Commands.search("log", [])), ["power:logout"]);
        compare(ids(Commands.search("sleep", [])), ["power:suspend"]);
        compare(Commands.search("ock", []).length, 0);
    }

    function test_profiles() {
        compare(ids(Commands.search("work", profiles)), ["profile:work"]);
        // The active profile has no switch, but Back to normal appears.
        compare(ids(Commands.search("game", profiles)), []);
        verify(ids(Commands.search("profile", profiles)).indexOf("profile-off") >= 0);
        compare(ids(Commands.search("profile off", [{ id: "w", name: "W", active: false }])), []);
    }

    function test_switches_say_what_they_will_do() {
        function titles(q, st) { return Commands.search(q, [], st).map(function (r) { return r.title; }); }
        compare(titles("dark", {}), ["Turn on dark mode"]);
        compare(titles("dark", { dark: true }), ["Turn on light mode"]);
        compare(titles("turn on dark mode", {}), ["Turn on dark mode"]);
        compare(titles("do not", { dnd: true }), ["Turn off Do not disturb"]);
        compare(titles("night light", { night: false }), ["Turn on the night light"]);
        compare(titles("rec", { recording: true }), ["Stop recording"]);
        compare(titles("copy text", {}), ["Copy text from the screen"]);
        // Only with a slideshow is there a next one, and an unknown state is no error.
        compare(titles("wallpaper", {}), []);
        compare(titles("next wall", { slideshow: true }), ["Next wallpaper"]);
        compare(Commands.search("dark", []).length, 1);
        compare(titles("turn on", {}), []);
    }

    function test_switches_are_run_by_the_shell() {
        compare(JSON.stringify(Commands.activation("do:dnd")), JSON.stringify({ run: "dnd" }));
        compare(Commands.activation("do:format"), null);
        var a = L.activation("commands", { id: "do:record" });
        compare(a.kind, "switch");
        compare(a.run, "record");
        verify(a.close);
        a = L.activation("clipboard", { id: "12" });
        compare(a.kind, "switch");
        compare(a.run, "clip:12");
    }

    function test_conversions() {
        var a = L.activation("convert", { id: "0", actions: ["copy"] });
        compare(a.kind, "copy");
        compare(a.close, false);
        a = L.activation("convert", { id: "rates-setting", actions: ["open"] });
        compare(a.kind, "activate");
        verify(a.close);
        // One that names both sides leads over an app; an offered one doesn't.
        var apps = [{ id: "a", name: "5 miles", score: 1, kind: "prefix" }];
        function lead(score) {
            return Rank.merge(apps, { convert: { provider: "convert", provider_name: "Convert", generation: 1,
                                                 items: [{ id: "0", score: score }] } }, 1).topHit.provider;
        }
        compare(lead(1), "convert");
        compare(lead(0.45), "apps");
    }

    function test_clipboard_rows() {
        var es = [{ id: 1, kind: "text", preview: "Invoice  42\nfor Ann", created: 100 },
                  { id: 2, kind: "image", preview: "invoice.png", created: 100 },
                  { id: 3, kind: "text", preview: "other", created: 100 }];
        var rows = Clip.results(es, "invoice", 460);
        compare(rows.length, 1);
        compare(rows[0].id, "1");
        compare(rows[0].title, "Invoice 42 for Ann");
        compare(rows[0].subtitle, "Copied 6m ago");
        verify(rows[0].noTop);
        compare(Clip.results(es, "in", 460), []);
    }

    function test_activation_table() {
        compare(JSON.stringify(Commands.activation("power:lock")), JSON.stringify({ call: "Power", args: ["lock"] }));
        compare(JSON.stringify(Commands.activation("profile:work")), JSON.stringify({ call: "ApplyProfile", args: ["work"] }));
        compare(JSON.stringify(Commands.activation("profile-off")), JSON.stringify({ call: "ProfileOff", args: [] }));
        compare(Commands.activation("power:format-disk"), null);
        compare(Commands.activation("profile:"), null);
    }

    function test_launcher_routes_commands() {
        var a = L.activation("commands", { id: "power:suspend" });
        compare(a.kind, "command");
        compare(a.call, "Power");
        compare(JSON.stringify(a.args), JSON.stringify(["suspend"]));
        compare(L.activation("commands", { id: "nope" }), null);
    }

    function test_enter_runs_in_a_terminal_shift_enter_in_the_background() {
        var item = { id: "run-4", actions: ["terminal", "run"] };
        compare(JSON.stringify(L.activation("run", item).args), JSON.stringify([{ run_id: "run-4", terminal: true }]));
        compare(JSON.stringify(L.activation("run", item, true).args), JSON.stringify([{ run_id: "run-4" }]));
        compare(JSON.stringify(L.activation("run", { id: "run-4" }, true).args), JSON.stringify([{ run_id: "run-4" }]));
    }

    function test_shift_enter_takes_a_providers_second_action() {
        var item = { id: "x", actions: ["copy", "type"] };
        compare(L.activation("org.x.Emoji", item).args[2], "copy");
        compare(L.activation("org.x.Emoji", item, true).args[2], "type");
        compare(L.activation("org.x.Emoji", { id: "x", actions: ["copy"] }, true).args[2], "copy");
    }

    function test_noTop_commands_never_lead() {
        var pg = { commands: { provider: "commands", provider_name: "Commands", generation: 1,
                               items: [{ id: "power:poweroff", score: 0.8, noTop: true }] } };
        compare(Rank.merge([], pg, 1).topHit, null);
        pg.commands.items.push({ id: "power:lock", score: 0.5, noTop: false });
        compare(Rank.merge([], pg, 1).topHit.item.id, "power:lock");
    }

    function test_app_sets() {
        var sets = [{ name: "Work", apps: [{ name: "Firefox" }, { name: "kyko" }] }];
        var rows = Commands.setRows("wor", sets);
        compare(rows.length, 1);
        compare(rows[0].title, "Open the set Work");
        compare(rows[0].subtitle, "Firefox, kyko");
        compare(Commands.activation(rows[0].id), { call: "AppSets", args: ["open", "Work"] });
        compare(Commands.setRows("app sets", sets).length, 1);
        compare(Commands.setRows("wo", sets), []);
        compare(Commands.setRows("music", sets), []);
        var save = Commands.setRows("save set Photo work", sets);
        compare(save[0].title, "Save the open apps as Photo work");
        compare(Commands.activation(save[0].id), { call: "AppSets", args: ["save", "Photo work"] });
        compare(Commands.setRows("save open apps as Evening", [])[0].id, "set-save:Evening");
        compare(Commands.setRows("save file", []), []);
    }
}
