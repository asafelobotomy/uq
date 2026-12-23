import QtQuick
import QtTest
import "../../shell/core"

TestCase {
    name: "bridge-protocol"

    property var sent: []
    SignalSpy { id: themeSpy; target: Bridge; signalName: "themeChanged" }
    SignalSpy { id: layoutSpy; target: Bridge; signalName: "layoutChanged" }
    SignalSpy { id: profileSpy; target: Bridge; signalName: "profileChanged" }
    SignalSpy { id: pickSpy; target: Bridge; signalName: "pickRequested" }
    SignalSpy { id: eventSpy; target: Bridge; signalName: "event" }
    SignalSpy { id: resultsSpy; target: Bridge; signalName: "searchResults" }
    SignalSpy { id: sleepSpy; target: Bridge; signalName: "prepareForSleep" }
    SignalSpy { id: lockReqSpy; target: Bridge; signalName: "lockRequested" }

    function init() {
        sent = [];
        Bridge.reset();
        Bridge.writer = function (s) { sent.push(s); };
        Bridge.processStarted();
        themeSpy.clear(); layoutSpy.clear(); profileSpy.clear(); pickSpy.clear(); eventSpy.clear(); resultsSpy.clear();
        sleepSpy.clear(); lockReqSpy.clear();
    }

    function test_hello_sets_state() {
        verify(!Bridge.connected);
        Bridge.feed('{"v":1,"event":"Hello","data":{"v":1,"uqd_up":true,"locked":false}}');
        verify(Bridge.connected);
        verify(Bridge.uqdUp);
    }

    function test_call_resolves_and_rejects() {
        var got = null, err = null;
        Bridge.call("Ping", []).then(function (v) { got = v; });
        var req = JSON.parse(sent[0]);
        compare(req.v, 1); compare(req.call, "Ping");
        Bridge.feed(JSON.stringify({ v: 1, id: req.id, ok: "pong" }));
        compare(got, "pong");

        Bridge.call("Bad", []).catch(function (e) { err = e; });
        var req2 = JSON.parse(sent[1]);
        Bridge.feed(JSON.stringify({ v: 1, id: req2.id, err: "nope" }));
        compare(err, "nope");
    }

    function test_pending_rejected_on_exit() {
        var err = null;
        Bridge.call("Slow", []).catch(function (e) { err = e; });
        Bridge.processExited();
        verify(err !== null);
        verify(!Bridge.connected);
        compare(Object.keys(Bridge.pending).length, 0);
    }

    function test_events_and_properties() {
        Bridge.feed('{"v":1,"event":"ThemeChanged","data":{"name":"a","variant":"dark","tokens_path":"/x"}}');
        compare(themeSpy.count, 1);
        Bridge.feed('{"v":1,"event":"LayoutChanged","data":{"workspace":2,"layout":"dwindle"}}');
        compare(layoutSpy.count, 1);
        compare(layoutSpy.signalArguments[0][0], "2");
        compare(layoutSpy.signalArguments[0][1], "dwindle");
        // A named workspace's selector comes through as is, so the bar's map key matches.
        Bridge.feed('{"v":1,"event":"LayoutChanged","data":{"workspace":"name:web","layout":"master"}}');
        compare(layoutSpy.count, 2);
        compare(layoutSpy.signalArguments[1][0], "name:web");
        compare(layoutSpy.signalArguments[1][1], "master");
        Bridge.feed('{"v":1,"event":"ProfileChanged","data":{"id":"gaming"}}');
        Bridge.feed('{"v":1,"event":"ProfileChanged","data":{"id":""}}');
        Bridge.feed('{"v":1,"event":"ProfileChanged","data":null}');
        compare(profileSpy.count, 2);
        compare(profileSpy.signalArguments[0][0], "gaming");
        compare(profileSpy.signalArguments[1][0], "");
        Bridge.feed('{"v":1,"event":"PickRequested","data":{"token":"0123456789abcdef0123456789abcdef"}}');
        Bridge.feed('{"v":1,"event":"PickRequested","data":null}');
        compare(pickSpy.count, 1);
        compare(pickSpy.signalArguments[0][0], "0123456789abcdef0123456789abcdef");
        compare(Bridge.weather, null);
        Bridge.feed('{"v":1,"event":"Weather","data":{"temp_c":3,"code":1,"is_day":true,"location_name":"Oslo"}}');
        compare(Bridge.weather.location_name, "Oslo");
        Bridge.feed('{"v":1,"event":"Weather","data":null}');
        compare(Bridge.weather, null);
        Bridge.feed('{"v":1,"event":"PublicIp","data":{"country_code":"NO","country":"Norway"}}');
        compare(Bridge.publicIp.country_code, "NO");
        Bridge.feed('{"v":1,"event":"UqdDown","data":{}}');
        verify(!Bridge.uqdUp);
        Bridge.feed('{"v":1,"event":"UqdUp","data":{}}');
        verify(Bridge.uqdUp);
        verify(eventSpy.count >= 6);
    }

    function test_search_results_signal() {
        Bridge.feed('{"v":1,"event":"SearchResults","data":{"generation":3,"provider":"calc","provider_name":"Calculator","source_dir":"builtin","items":[{"id":"calc","title":"2"}]}}');
        compare(resultsSpy.count, 1);
        compare(resultsSpy.signalArguments[0][0].generation, 3);
        compare(resultsSpy.signalArguments[0][0].items[0].title, "2");
        Bridge.feed('{"v":1,"event":"SearchResults","data":null}');
        compare(resultsSpy.count, 1);
    }

    function test_junk_ignored() {
        Bridge.feed("garbage");
        Bridge.feed('{"v":2,"event":"ThemeChanged"}');
        Bridge.feed('{"v":1,"id":999,"ok":1}');
        compare(themeSpy.count, 0);
    }

    function test_notif_owner_event() {
        compare(Bridge.notifOwner.known, false);
        compare(Bridge.notifOwner.owner, null);
        compare(Bridge.notifOwner.name, "");
        compare(Bridge.notifOwner.self, false);
        Bridge.feed('{"v":1,"event":"NotifOwner","data":{"owner":":1.7","pid":42,"name":"mako","self":false}}');
        compare(Bridge.notifOwner.known, true);
        compare(Bridge.notifOwner.owner, ":1.7");
        compare(Bridge.notifOwner.name, "mako");
        compare(Bridge.notifOwner.self, false);
        Bridge.feed('{"v":1,"event":"NotifOwner","data":{"owner":":1.2","pid":9,"name":"quickshell","self":true}}');
        compare(Bridge.notifOwner.self, true);
        Bridge.feed('{"v":1,"event":"NotifOwner","data":{"owner":null,"pid":null,"name":null,"self":false}}');
        compare(Bridge.notifOwner.known, true);
        compare(Bridge.notifOwner.owner, null);
        compare(Bridge.notifOwner.name, "");
        compare(Bridge.notifOwner.self, false);
        Bridge.reset();
        compare(Bridge.notifOwner.known, false);
        compare(Bridge.notifOwner.owner, null);
        Bridge.feed('{"v":1,"event":"NotifOwner","data":"junk"}');
        compare(Bridge.notifOwner.known, false);
        Bridge.feed('{"v":1,"event":"NotifOwner","data":null}');
        compare(Bridge.notifOwner.known, false);
    }

    function test_sharing_from_screencast() {
        verify(!Bridge.sharing);
        Bridge.handleRawEvent("screencastv2", "1,monitor,DP-1");
        verify(Bridge.sharing);
        Bridge.handleRawEvent("screencastv2", "0,monitor,DP-1");
        verify(!Bridge.sharing);
        Bridge.handleRawEvent("other", "1,monitor,DP-1");
        verify(!Bridge.sharing);
        Bridge.ownPicture("5a1", "Inbox, 3 new", true);
        Bridge.handleRawEvent("screencastv2", "1,window,Inbox, 3 new");
        verify(!Bridge.sharing);
        Bridge.handleRawEvent("screencastv2", "0,window,Inbox, 3 new");
        // Hyprland may use the old title or the new one from here on.
        Bridge.handleRawEvent("windowtitlev2", "5a1,Inbox, 4 new");
        Bridge.handleRawEvent("screencastv2", "1,window,Inbox, 4 new");
        verify(!Bridge.sharing);
        Bridge.handleRawEvent("closewindow", "5a1");
        Bridge.handleRawEvent("screencastv2", "0,window,Inbox, 4 new");
        verify(!Bridge.sharing);
    }

    function test_no_pictures_of_a_window_uq_closes() {
        Bridge.call("Dispatch", ["focus_window", { address: "0x5a1" }]);
        compare(Bridge.closing, "");
        Bridge.call("Dispatch", ["close", { address: "0x5a1" }]);
        compare(Bridge.closing, "0x5a1");
        // One that stays (unsaved work) gets its pictures back.
        Bridge.closingTimer.interval = 20;
        Bridge.closingTimer.restart();
        tryCompare(Bridge, "closing", "");
        Bridge.closingTimer.interval = 3000;
    }

    function test_restart_backoff_and_stable_reset() {
        Bridge.stableMs = 50;
        Bridge.processExited();
        compare(Bridge.attempt, 1);
        compare(Bridge.restartDelay, 1000);
        Bridge.processStarted();
        Bridge.processExited();
        compare(Bridge.attempt, 2);
        compare(Bridge.restartDelay, 2000);
        Bridge.processStarted();
        wait(150);
        compare(Bridge.attempt, 0);
    }

    function test_double_exit_counts_once() {
        Bridge.processExited();
        Bridge.processExited();
        compare(Bridge.attempt, 1);
    }

    function test_lockstate_event() {
        Bridge.feed('{"v":1,"event":"Hello","data":{"v":1,"uqd_up":true,"locked":true}}');
        verify(Bridge.locked);
        Bridge.feed('{"v":1,"event":"LockState","data":{"locked":false}}');
        verify(!Bridge.locked);
        Bridge.feed('{"v":1,"event":"LockState","data":{"locked":true}}');
        verify(Bridge.locked);
        Bridge.feed('{"v":1,"event":"LockState","data":null}');
        verify(Bridge.locked);
        Bridge.feed('{"v":1,"event":"LockState","data":{"locked":false}}');
        verify(!Bridge.locked);
        // Hello's value is only the initial one: a later Hello without the field doesn't lock.
        Bridge.feed('{"v":1,"event":"Hello","data":{"v":1,"uqd_up":true,"locked":false}}');
        verify(!Bridge.locked);
    }

    function test_sleep_signals() {
        Bridge.feed('{"v":1,"event":"PrepareForSleep","data":{"sleeping":true}}');
        compare(sleepSpy.count, 1);
        compare(sleepSpy.signalArguments[0][0], true);
        Bridge.feed('{"v":1,"event":"PrepareForSleep","data":{"sleeping":false}}');
        compare(sleepSpy.count, 2);
        compare(sleepSpy.signalArguments[1][0], false);
        Bridge.feed('{"v":1,"event":"PrepareForSleep","data":null}');
        compare(sleepSpy.count, 2);
        Bridge.feed('{"v":1,"event":"LockRequested","data":{}}');
        compare(lockReqSpy.count, 1);
    }
}
