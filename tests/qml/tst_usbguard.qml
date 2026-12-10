import QtQuick
import QtTest
import "../../shell/logic/usbguard.js" as G

TestCase {
    name: "usbguard"

    // As `usbguard watch` prints them (src/CLI/IPCSignalWatcher.cpp).
    function feedAll(lines) {
        var w = G.watcher(), out = [];
        for (var i = 0; i < lines.length; i++) {
            var ev = G.feed(w, lines[i]);
            if (ev)
                out.push(ev);
        }
        return out;
    }

    function test_insert_blocked_asks() {
        var ev = feedAll([
            "[IPC] Connected",
            "[device] PresenceChanged: id=12",
            " event=Insert",
            " target=block",
            ' device_rule=block id 0781:5583 serial "4C53" name "Ultra Fit" hash "abc" parent-hash "def" via-port "1-2" with-interface 08:06:50 with-connect-type "hotplug"'
        ]);
        compare(ev.length, 1);
        compare(ev[0].op, "ask");
        compare(ev[0].device.id, "12");
        compare(ev[0].device.name, "Ultra Fit");
        compare(ev[0].device.what, "a drive");
        verify(!ev[0].device.warn);
    }

    function test_allowed_insert_and_removal() {
        var ev = feedAll([
            "[device] PresenceChanged: id=3", " event=Insert", " target=allow", ' device_rule=allow id 046d:c52b name "Receiver" with-interface 03:01:01',
            "[device] PresenceChanged: id=12", " event=Remove", " target=block", " device_rule=block id 0781:5583",
            "[device] PolicyChanged: id=13", " target_old=block", " target_new=allow", " device_rule=allow id 1:2", " rule_id=7"
        ]);
        compare(ev, [{ op: "gone", id: "12" }, { op: "gone", id: "13" }]);
    }

    function test_keyboard_that_is_also_a_drive_warns() {
        var d = G.device("5", 'block id dead:beef name "Totally a drive" with-interface { 08:06:50 03:01:01 }');
        compare(d.what, "a drive and a keyboard or mouse");
        verify(d.warn);
        verify(!G.device("6", 'block with-interface { 03:01:01 03:00:00 01:01:00 }').warn);
    }

    function test_names_are_cleaned_and_fall_back() {
        compare(G.device("1", 'block id 1234:abcd name "Bad\\"\u0007 name"').name, 'Bad" name');
        compare(G.device("1", "block id 1234:abcd").name, "USB device 1234:abcd");
        compare(G.device("1", "block").what, "a USB device");
    }

    function test_blocked_list_and_queue() {
        var list = G.parseBlocked('12: block id 0781:5583 name "Ultra" with-interface 08:06:50\n13: block id 1:2\nnoise');
        compare(list.map(function (d) { return d.id; }), ["12", "13"]);
        var q = G.add(G.add([], list[0]), list[0]);
        compare(q.length, 1);
        compare(G.drop(q, 12).length, 0);
    }

    function test_commands() {
        compare(G.command("once", "12"), ["usbguard", "allow-device", "12"]);
        compare(G.command("always", 12), ["usbguard", "allow-device", "-p", "12"]);
        compare(G.command("keep", "12"), []);
        compare(G.command("once", "12; rm"), []);
    }
}
