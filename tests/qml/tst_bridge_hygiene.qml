import QtQuick
import QtTest
import "../../shell/core"

// Bridge.qml's pending map, reset and "busy" replies, and Settings' first-load retry.
TestCase {
    name: "bridge-hygiene"

    property var sent: []

    function init() {
        sent = [];
        Bridge.reset();
        Bridge.writer = function (s) { sent.push(JSON.parse(s)); };
        Bridge.processStarted();
    }

    function lastId(name) {
        for (var i = sent.length - 1; i >= 0; i--)
            if (sent[i].call === name)
                return sent[i].id;
        return -1;
    }

    // Ids that name Object.prototype members are not pending calls.
    function test_inherited_names_are_not_pending() {
        var got = null;
        Bridge.call("Ping", []).then(function (v) { got = v; });
        Bridge.feed('{"v":1,"id":"toString","ok":1}');
        Bridge.feed('{"v":1,"id":"__proto__","ok":1}');
        Bridge.feed('{"v":1,"id":"constructor","err":"x"}');
        compare(got, null);
        compare(Object.keys(Bridge.pending).length, 1);
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("Ping"), ok: "pong" }));
        compare(got, "pong");
        compare(Object.keys(Bridge.pending).length, 0);
    }

    function test_reset_clears_lock_and_config_error() {
        Bridge.feed('{"v":1,"event":"Hello","data":{"v":1,"uqd_up":true,"locked":true}}');
        Bridge.feed('{"v":1,"event":"ConfigError","data":{"message":"bad line"}}');
        verify(Bridge.locked);
        compare(Bridge.configError, "bad line");
        var err = null;
        Bridge.call("Slow", []).catch(function (e) { err = e; });
        Bridge.reset();
        verify(!Bridge.locked);
        compare(Bridge.configError, "");
        compare(err, "reset");
    }

    // A full bridge answers "busy": the call fails, and it is logged once per busy spell.
    function test_busy_rejects_and_logs_once() {
        failOnWarning(/uq\[SHELL-003\]/);
        ignoreWarning(/uq\[SHELL-003\]/);
        var errs = [];
        for (var i = 0; i < 3; i++)
            Bridge.call("Dispatch", []).catch(function (e) { errs.push(e); });
        sent.forEach(function (r) { Bridge.feed(JSON.stringify({ v: 1, id: r.id, err: "busy" })); });
        compare(errs, ["busy", "busy", "busy"]);
        verify(Bridge.busy);
        compare(Object.keys(Bridge.pending).length, 0);

        var ok = false;
        Bridge.call("Ping", []).then(function () { ok = true; });
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("Ping"), ok: null }));
        verify(ok);
        verify(!Bridge.busy);
    }

    function test_busy_logs_again_after_recovering() {
        ignoreWarning(/uq\[SHELL-003\]/);
        ignoreWarning(/uq\[SHELL-003\]/);
        Bridge.call("A", []).catch(function () {});
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("A"), err: "busy" }));
        Bridge.call("B", []);
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("B"), ok: 1 }));
        Bridge.call("C", []).catch(function () {});
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("C"), err: "busy" }));
        verify(Bridge.busy);
        Bridge.reset();
        verify(!Bridge.busy);
    }

    // GetSettings failing before the first load (uqd still starting) is asked again with the
    // bridge's backoff; once loaded, a failed refresh keeps what it has.
    function test_first_settings_load_retries_with_backoff() {
        Settings.loaded = false;
        Settings.loadAttempt = 0;
        Settings.loadRetry.stop();
        failOnWarning(/uq\[SHELL-001\]/);
        ignoreWarning(/uq\[SHELL-001\]/);

        Settings.refresh();
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("GetSettings"), err: "uqd is not running" }));
        verify(Settings.loadRetry.running);
        compare(Settings.loadRetry.interval, 1000);

        Settings.loadRetry.stop();
        Settings.refresh();
        ignoreWarning(/uq\[SHELL-003\]/);
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("GetSettings"), err: "busy" }));
        compare(Settings.loadRetry.interval, 2000);
        compare(Settings.loadAttempt, 2);

        Settings.loadRetry.stop();
        Settings.refresh();
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("GetSettings"), ok: { pinned: ["a"] } }));
        verify(Settings.loaded);
        compare(Settings.loadAttempt, 0);
        verify(!Settings.loadRetry.running);
        compare(Settings.values.pinned, ["a"]);

        Settings.refresh();
        Bridge.feed(JSON.stringify({ v: 1, id: lastId("GetSettings"), err: "uqd is not running" }));
        verify(!Settings.loadRetry.running);
        verify(Settings.loaded);
    }
}
