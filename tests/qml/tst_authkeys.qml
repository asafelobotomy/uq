import QtQuick
import QtTest
import "../../greeter"
import "../../shell/auth"
import "../../shell/logic/authkeys.js" as A

// The lock and login screens' on-screen keyboard: shell/logic/authkeys.js, auth/AuthKeys.qml on
// its own, and inside greeter/Greeter.qml (Down from the password field, typing, Enter, Esc, and
// uqpad's automatic show and hide).
TestCase {
    id: tc
    name: "authkeys"
    width: 1000; height: 1100
    when: windowShown
    visible: true

    function key(id, rows) {
        rows = rows || A.rows({ signs: false, shift: 0 });
        for (var r = 0; r < rows.length; r++)
            for (var c = 0; c < rows[r].length; c++)
                if (rows[r][c].id === id)
                    return rows[r][c];
        return null;
    }

    function test_rows_are_ten_units_wide() {
        for (var signs of [false, true]) {
            var rows = A.rows({ signs: signs, shift: 0 });
            compare(rows.length, 5);
            for (var r of rows)
                compare(r.reduce(function (n, k) { return n + k.w; }, 0), A.UNITS);
        }
        verify(key("c:Q", A.rows({ signs: false, shift: 1 })));
        verify(key("c:€", A.rows({ signs: true, shift: 0 })));
    }

    function test_press_edits_at_the_cursor() {
        var s = { signs: false, shift: 1 };
        var r = A.press(key("c:a"), "bc", 0, s, 512);
        compare(r.text, "abc");
        compare(r.pos, 1);
        compare(r.state.shift, 0, "one-shot Shift lets go");
        r = A.press({ kind: "edit", key: "bksp" }, "abc", 1, s, 512);
        compare([r.text, r.pos], ["bc", 0]);
        r = A.press({ kind: "edit", key: "bksp" }, "abc", 0, s, 512);
        compare([r.text, r.pos], ["abc", 0]);
        compare(A.press({ kind: "edit", key: "left" }, "ab", 0, s, 512).pos, 0);
        compare(A.press({ kind: "edit", key: "right" }, "ab", 2, s, 512).pos, 2);
        verify(A.press({ kind: "edit", key: "enter" }, "ab", 2, s, 512).accept);
        compare(A.press(key("c:a"), "xy", 2, s, 2).text, "xy", "full field takes no more");
        compare(A.press(key("shift"), "", 0, { shift: 2 }, 9).state.shift, 0);
        verify(A.press(key("layer"), "", 0, s, 9).state.signs);
    }

    function test_typed_takes_printable_keys_only() {
        verify(A.typed("a", 0));
        verify(A.typed(" ", Qt.ShiftModifier));
        verify(!A.typed("a", Qt.ControlModifier));
        verify(!A.typed("\b", 0));
        verify(!A.typed("", 0));
        verify(!A.typed("ab", 0));
    }

    Component {
        id: fakeC
        QtObject {
            property var calls: []
            signal authMessage(string message, bool error, bool responseRequired, bool echoResponse)
            signal authFailure(string message)
            signal readyToLaunch()
            signal launched()
            signal error(string error)
            function createSession(user) { calls.push(["create", user]); }
            function respond(text) { calls.push(["respond", text]); }
            function cancelSession() { calls.push(["cancel"]); }
            function launch(command, env, quit) { calls.push(["launch", command, env, quit]); }
        }
    }
    Component { id: authC; Auth {} }
    Component { id: greeterC; Greeter {} }

    function find(item, name) {
        if (!item)
            return null;
        if (item.objectName === name)
            return item;
        var kids = item.children || [];
        for (var i = 0; i < kids.length; i++) {
            var f = find(kids[i], name);
            if (f)
                return f;
        }
        return null;
    }

    function make() {
        var fake = createTemporaryObject(fakeC, tc);
        var auth = createTemporaryObject(authC, tc, { greetd: fake });
        var g = createTemporaryObject(greeterC, tc, {
            auth: auth, width: 1000, height: 1100,
            users: [{ name: "alice", label: "Alice", avatar: "" }],
            sessions: [{ id: "uq", name: "uQ", command: "/usr/bin/uq-session" }]
        });
        g.start("alice");
        return { fake: fake, g: g, keys: find(g, "authKeys"), field: find(g, "passwordField") };
    }

    function test_down_from_the_field_types_with_the_arrows() {
        var t = make();
        tryVerify(function () { return t.field.activeFocus || t.keys.field === t.field; });
        verify(!t.keys.open);
        keyClick(Qt.Key_Down);
        verify(t.keys.open);
        verify(t.keys.activeFocus);
        compare(t.keys.field, t.field);
        // The highlight starts on "g" (row 2, col 4): Enter types it, then one step right.
        keyClick(Qt.Key_Return);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Space);
        compare(t.field.text, "gh");
        // A real key still types; Backspace takes it back.
        keyClick(Qt.Key_X, Qt.NoModifier);
        compare(t.field.text, "ghx");
        keyClick(Qt.Key_Backspace);
        compare(t.field.text, "gh");
        // Esc puts the keys away and the field has the keyboard again.
        keyClick(Qt.Key_Escape);
        verify(!t.keys.open);
        verify(t.keys.dismissed);
    }

    function test_enter_on_the_keys_logs_in() {
        var t = make();
        t.keys.show(true);
        t.field.text = "pw";
        t.keys.press({ kind: "edit", key: "enter" });
        compare(t.fake.calls[t.fake.calls.length - 1][0], "create");
        compare(t.fake.calls[t.fake.calls.length - 1][1], "alice");
    }

    function test_pad_auto_show_waits_after_a_dismiss() {
        var t = make();
        t.g.padEvent("auto-show");
        verify(t.keys.open);
        verify(t.keys.auto);
        verify(!t.keys.activeFocus, "an automatic show leaves the field focused");
        t.g.padEvent("auto-hide");
        verify(!t.keys.open);
        t.g.padEvent("toggle");
        verify(t.keys.open);
        verify(t.keys.activeFocus);
        t.g.padEvent("auto-hide");
        verify(t.keys.open, "moving onto the keys is not the field going away");
        t.g.padEvent("toggle");
        verify(!t.keys.open);
        t.g.padEvent("auto-show");
        verify(!t.keys.open, "put away by hand: no automatic show for this field");
    }

    function test_mouse_click_types_and_keeps_the_field() {
        var t = make();
        t.keys.show(false);
        t.field.forceActiveFocus();
        wait(50);
        mouseClick(t.keys, t.keys.unit * 0.5, t.keys.unit * 1.5);
        compare(t.field.text, "q");
    }
}
