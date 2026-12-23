import QtQuick
import QtTest
import "../../shell/logic/sharing.js" as S

// uQ's own pictures of windows aren't someone sharing the screen; everything else is.
TestCase {
    name: "sharing"

    function after(state, events, now) {
        return events.reduce(function (s, e) { return S.event(s, e, now || 0); }, state);
    }

    function test_a_monitor_or_window_someone_captures_is_sharing() {
        verify(S.sharing(after(S.start(), ["1,monitor,DP-1"])));
        verify(!S.sharing(after(S.start(), ["1,monitor,DP-1", "0,monitor,DP-1"])));
        verify(S.sharing(after(S.start(), ["1,window,Notes"])));
        verify(S.sharing(after(S.start(), ["1,region,DP-1"])));
        // One of two ending leaves the other.
        verify(S.sharing(after(S.start(), ["1,monitor,DP-1", "1,window,Notes", "0,window,Notes"])));
        verify(!S.sharing(after(S.start(), ["", "junk", "2,window,x"])));
    }
    // uQ starts or stops taking a picture of the window at address `a`.
    function take(s, a, title, now) { return S.claim(s, a, title, true, now || 0); }
    function done(s, a, now) { return S.claim(s, a, "", false, now || 0); }

    function test_our_own_picture_is_not() {
        var s = take(S.start(), "0x1", "Mail, 3 new");
        s = after(s, ["1,window,Mail, 3 new"]);
        verify(!S.sharing(s));
        // Its end arrives after the picture is done, and is ours too.
        s = after(done(s, "0x1", 100), ["0,window,Mail, 3 new"], 900);
        verify(!S.sharing(s));
    }
    function test_a_real_share_still_shows_while_we_take_pictures() {
        var s = after(take(S.start(), "0x1", "Mail"), ["1,window,Mail"]);
        verify(S.sharing(after(s, ["1,window,Notes"])));
        verify(S.sharing(after(s, ["1,monitor,DP-1"])));
        // The same window, by someone else, also when uQ shows it in two places.
        verify(S.sharing(after(s, ["1,window,Mail"])));
        verify(S.sharing(after(take(s, "0x1", "Mail"), ["1,window,Mail"])));
    }
    function test_our_picture_ending_leaves_a_real_share_on() {
        var s = after(S.start(), ["1,window,Notes"]);
        s = after(take(s, "0x1", "Mail"), ["1,window,Mail", "0,window,Mail"]);
        verify(S.sharing(s));
    }
    function test_a_claim_runs_out() {
        var s = done(take(S.start(), "0x1", "Mail"), "0x1", 100);
        verify(!S.sharing(after(s, ["1,window,Mail"], 100 + S.LATE_MS - 1)));
        verify(S.sharing(after(s, ["1,window,Mail"], 100 + S.LATE_MS + 1)));
    }
    // Hyprland keeps calling a window what it was called at uQ's first picture of it.
    function test_a_window_that_changed_its_title() {
        var s = after(take(S.start(), "0x1", "Inbox (1)"), ["1,window,Inbox (1)", "0,window,Inbox (1)"]);
        s = S.titled(done(s, "0x1", 100), "0x1", "Inbox (2)", 60000);
        s = after(take(s, "0x1", "Inbox (2)", 90000), ["1,window,Inbox (1)"], 90000);
        verify(!S.sharing(s));
        s = after(s, ["0,window,Inbox (1)"], 91000);
        // Changed size: the title of that moment, one uQ never saw as it took a picture.
        s = S.titled(S.titled(s, "0x1", "Inbox (3)", 92000), "0x1", "Inbox (4)", 93000);
        verify(!S.sharing(after(s, ["1,window,Inbox (3)"], 94000)));
        // Not while uQ takes no picture of it.
        verify(S.sharing(after(done(s, "0x1", 94000), ["1,window,Inbox (1)"], 99000)));
    }
    function test_many_titles_keep_the_one_in_use() {
        var s = after(take(S.start(), "0x1", "0%"), ["1,window,0%", "0,window,0%"]);
        for (var i = 1; i < S.NAMES * 2; i++)
            s = S.titled(s, "0x1", i + " done", 0);
        verify(s.own["0x1"].names.length <= S.NAMES);
        verify(!S.sharing(after(s, ["1,window,0%"])));
    }
    function test_long_and_broken_titles() {
        var title = "a\nb" + "x".repeat(3000);
        verify(!S.sharing(after(take(S.start(), "0x1", title), ["1,window," + ("a b" + "x".repeat(3000)).slice(0, 1015)])));
    }
    function test_a_window_that_closed() {
        var s = S.closed(after(take(S.start(), "0x1", "Mail"), ["1,window,Mail"]), "0x1", 0);
        s = done(s, "0x1", 10);
        // Its end is still ours, so it leaves a real share of another window on.
        s = after(s, ["1,window,Notes", "0,window,Mail"], 20);
        verify(S.sharing(s));
        // Forgotten later, and the address can be another window's.
        s = take(s, "0x2", "Other", S.LATE_MS + 1);
        compare(Object.keys(s.own), ["0x2"]);
        s = done(s, "0x3", S.LATE_MS + 1);
        compare(Object.keys(s.own), ["0x2"]);
        compare(take(S.closed(take(S.start(), "0x1", "Mail"), "0x1", 0), "0x1", "New", 5).own["0x1"].names, ["New"]);
    }
    function test_a_title_like_a_built_in_name() {
        verify(!S.sharing(after(take(S.start(), "0x1", "toString"), ["1,window,toString"])));
        verify(S.sharing(after(S.start(), ["1,window,constructor"])));
    }
    function test_two_windows_with_one_name() {
        var s = take(take(S.start(), "0x1", "New tab"), "0x2", "New tab");
        s = after(s, ["1,window,New tab", "1,window,New tab"]);
        verify(!S.sharing(s));
        verify(S.sharing(after(s, ["1,window,New tab"])));
        verify(!S.sharing(after(s, ["0,window,New tab", "0,window,New tab"])));
    }
}
