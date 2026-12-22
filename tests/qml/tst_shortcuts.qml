import QtQuick
import QtTest
import "../../shell/logic/shortcuts.js" as K
import "../../shell/logic/switcher.js" as S

TestCase {
    name: "shortcuts"

    function bind(id, group, label, keys, more) {
        return Object.assign({ id: id, group: group, label: label, combo_text: keys, enabled: true, is_default: true }, more || {});
    }
    function list() {
        var b = [bind("uq.terminal", "apps", "Open a terminal", "Super + Enter"),
                 bind("uq.close", "windows", "Close the window", "Super + Q", { is_default: false }),
                 bind("uq.off", "windows", "Off", "Super + X", { enabled: false }),
                 bind("uq.none", "windows", "No keys", null)];
        for (var i = 1; i <= 10; i++)
            b.push(bind("uq.ws.focus." + i, "ws", "Go to workspace " + i, "Super + " + i % 10));
        b.push({ id: "c1", group: "custom", label: "x", name: "Notes", combo_text: "Super + J", enabled: true, is_default: false });
        return { binds: b, user_lua: [{ line: 3, text: "Mine", combo_text: "Super + K" }],
                 groups: [{ id: "apps", label: "Apps" }, { id: "windows", label: "Windows" }, { id: "ws", label: "Workspaces" },
                          { id: "media", label: "Media" }, { id: "custom", label: "Your own" }] };
    }
    function names(gs) {
        return gs.map(function (g) { return g.label + ":" + g.rows.map(function (r) { return r.label; }).join(","); });
    }

    function test_groups() {
        var gs = K.groups(list());
        compare(names(gs), ["Apps:Open a terminal", "Windows:Close the window", "Workspaces:Go to workspace 1 to 10", "Your own:Notes,Mine"]);
        compare(gs[2].rows[0].keys, ["Super", "1 … 0"]);
        verify(gs[1].rows[0].own);
        verify(!gs[0].rows[0].own);
        compare(K.groups(null), []);
        compare(K.groups({ binds: [null, 3], groups: [] }), []);
    }

    // With one workspace key changed, every one of them is listed as it is.
    function test_a_changed_family_is_spelt_out() {
        var l = list();
        l.binds[6].is_default = false;
        compare(K.groups(l)[2].rows.length, 10);
    }

    function test_filter() {
        var gs = K.groups(list());
        compare(names(K.filter(gs, "WINDOW")), ["Windows:Close the window"]);
        compare(names(K.filter(gs, "super+q")), ["Windows:Close the window"]);
        compare(names(K.filter(gs, "workspace 7")), ["Workspaces:Go to workspace 1 to 10"]);
        compare(K.filter(gs, "zzz"), []);
        compare(K.filter(gs, "  "), gs);
    }

    function test_columns_keep_every_row_once() {
        var gs = [3, 25, 1, 12, 6].map(function (n, i) {
            var rows = [];
            for (var k = 0; k < n; k++)
                rows.push(i + "-" + k);
            return { label: "g" + i, rows: rows };
        });
        for (var n = 1; n < 6; n++) {
            var cs = K.columns(gs, n), all = [];
            verify(cs.length <= n);
            cs.forEach(function (c) { c.forEach(function (g) { verify(g.rows.length > 0); all = all.concat(g.rows); }); });
            compare(all.length, 47);
            compare(all[0], "0-0");
            compare(all[46], "4-5");
        }
        compare(K.columns([], 3), [[]]);
    }

    function test_switching_within_an_app() {
        var l = [{ address: "1", cls: "a" }, { address: "2", cls: "b" }, { address: "3", cls: "a" }];
        compare(S.ofApp(l, "a").length, 2);
        compare(S.ofApp(l, "").length, 3);
    }
}
