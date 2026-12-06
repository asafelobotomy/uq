import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

TestCase {
    id: tc
    name: "AutostartRow"
    visible: true
    when: windowShown
    width: 800
    height: 400

    Component {
        id: comp
        AutostartRow {
            width: 800
            opensFiles: false
        }
    }

    function app(extra) {
        return Object.assign({
            id: "nm-applet.desktop",
            name: "Network",
            icon: "",
            source: "system",
            enabled: true,
            can_toggle: true,
            delay: 0,
            minimize: false,
            status: "running",
            status_text: "Running",
            reason: null,
            exit: null,
            signal: null,
            log: [],
            command_text: null,
            origin: { source: "uq", detail: null }
        }, extra || {});
    }
    function make(extra) {
        const row = createTemporaryObject(comp, tc, { app: app(extra) });
        verify(row);
        return row;
    }
    function child(row, name) {
        const c = findChild(row, name);
        verify(c, "no " + name);
        return c;
    }

    function test_name_is_plain_text() {
        const row = make({ name: "<b>x</b>" });
        const label = child(row, "appName");
        compare(label.text, "<b>x</b>");
        compare(label.textFormat, Text.PlainText);
        compare(child(row, "appStatus").textFormat, Text.PlainText);
    }

    function test_log_lines_plain() {
        const row = make({
            status: "failed",
            status_text: "Failed (exit 1)",
            exit: 1,
            log: ["<i>oops</i>", "second line"]
        });
        const toggle = child(row, "logToggle");
        verify(toggle.visible, "a failed app offers what it printed");
        toggle.toggle();
        const first = child(row, "logLine0");
        compare(first.text, "<i>oops</i>");
        compare(first.textFormat, Text.PlainText);
        compare(child(row, "logLine1").text, "second line");
        verify(!child(make({ log: ["x"] }), "logToggle").visible, "only on failure");
    }

    function test_switch_disabled_when_cannot_toggle() {
        verify(child(make(), "appSwitch").enabled);
        const row = make({ can_toggle: false, status: "skipped", status_text: "Not installed" });
        verify(!child(row, "appSwitch").enabled);
        verify(!child(row, "appDelay").enabled);
        compare(child(row, "appStatus").text, "Not installed");
        const idle = make();
        idle.idle = false;
        verify(!child(idle, "appSwitch").enabled, "nothing while the page is busy");
    }

    function test_start_hidden_button() {
        const row = make();
        const hide = child(row, "appMinimize");
        verify(hide.enabled);
        verify(!hide.checked, "off unless the app is set to start hidden");
        verify(child(make({ minimize: true }), "appMinimize").checked);
        const chosen = [];
        row.minimizeChosen.connect(on => chosen.push(on));
        hide.toggle();
        hide.toggled();
        compare(chosen.length, 1);
        compare(chosen[0], true);
        verify(!child(make({ can_toggle: false }), "appMinimize").enabled);
        const busy = make();
        busy.idle = false;
        verify(!child(busy, "appMinimize").enabled, "nothing while the page is busy");
    }

    function test_run_and_stop_now() {
        const row = make();
        const button = child(row, "appRun");
        verify(button.running, "a running app offers Stop");
        compare(button.Accessible.name, "Stop now");
        let stops = 0, runs = 0;
        row.stopRequested.connect(() => stops++);
        row.runRequested.connect(() => runs++);
        button.clicked();
        compare(stops, 1);
        const idle = make({ status: "not_started" });
        const run = child(idle, "appRun");
        compare(run.Accessible.name, "Run now");
        verify(run.enabled);
        idle.runRequested.connect(() => runs++);
        run.clicked();
        compare(runs, 1);
        verify(!child(make({ status: "off", enabled: false }), "appRun").enabled, "an app that is off can't run");
        verify(!child(make({ status: "waiting" }), "appRun").enabled, "an app waiting for its delay starts by itself");
        compare(child(make({ timing_text: "Started 8 s after login" }), "appTiming").text, "Started 8 s after login");
        verify(!child(make(), "appTiming").visible);
    }

    function test_remove_only_for_added() {
        verify(!child(make({ source: "system" }), "removeApp").visible);
        verify(!child(make({ source: "yours" }), "removeApp").visible);
        const added = make({ id: "a-3f9c", source: "added", command_text: "backup-check --quiet" });
        verify(child(added, "removeApp").visible);
        compare(child(added, "appSource").text, "Added in uQ");
        compare(child(added, "appCommand").text, "backup-check --quiet");
        compare(child(make({ source: "yours" }), "appSource").text, "Yours");
        compare(child(make({ source: "app" }), "appSource").text, "The app asked to start at login");
        verify(!child(make({ source: "app" }), "removeApp").visible);
        compare(child(make(), "appSource").text, "From the system");
    }

    function test_origin_line_from_source() {
        const row = make({ origin: { source: "user_lua", detail: { line: 7, path: "/home/u/.config/hypr/user.lua" } } });
        const origin = child(row, "appOrigin");
        compare(origin.text, "Overridden in user.lua, line 7");
        compare(origin.textFormat, Text.PlainText);
        verify(origin.visible);
        // Shown once: not also in the source or status lines.
        verify(child(row, "appSource").text.indexOf("user.lua") < 0);
        verify(child(row, "appStatus").text.indexOf("user.lua") < 0);
        const plain = make();
        compare(child(plain, "appOrigin").text, "", "uQ's own value says nothing");
        const failed = make({ origin: { source: "error", detail: { message: "<b>no</b>" } } });
        compare(child(failed, "appOrigin").text, "<b>no</b>");
    }
}
