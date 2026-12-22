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
    function test_our_own_picture_is_not() {
        var s = S.claim(S.start(), "Mail, 3 new", true, 0);
        s = after(s, ["1,window,Mail, 3 new"]);
        verify(!S.sharing(s));
        // Its end arrives after the picture is done, and is ours too.
        s = after(S.claim(s, "Mail, 3 new", false, 100), ["0,window,Mail, 3 new"], 900);
        verify(!S.sharing(s));
    }
    function test_a_real_share_still_shows_while_we_take_pictures() {
        var s = after(S.claim(S.start(), "Mail", true, 0), ["1,window,Mail"]);
        verify(S.sharing(after(s, ["1,window,Notes"])));
        verify(S.sharing(after(s, ["1,monitor,DP-1"])));
        // The same window, by someone else.
        s = after(s, ["1,window,Mail"]);
        verify(S.sharing(s));
    }
    function test_our_picture_ending_leaves_a_real_share_on() {
        var s = after(S.start(), ["1,window,Notes"]);
        s = after(S.claim(s, "Mail", true, 0), ["1,window,Mail", "0,window,Mail"]);
        verify(S.sharing(s));
    }
    function test_a_claim_runs_out() {
        var s = S.claim(S.claim(S.start(), "Mail", true, 0), "Mail", false, 100);
        verify(!S.sharing(after(s, ["1,window,Mail"], 100 + S.LATE_MS - 1)));
        verify(S.sharing(after(s, ["1,window,Mail"], 100 + S.LATE_MS + 1)));
    }
    function test_a_title_like_a_built_in_name() {
        verify(!S.sharing(after(S.claim(S.start(), "toString", true, 0), ["1,window,toString"])));
        verify(S.sharing(after(S.start(), ["1,window,constructor"])));
    }
    function test_two_windows_with_one_name() {
        var s = S.claim(S.claim(S.start(), "New tab", true, 0), "New tab", true, 0);
        verify(!S.sharing(after(s, ["1,window,New tab", "1,window,New tab"])));
        verify(S.sharing(after(s, ["1,window,New tab", "1,window,New tab", "1,window,New tab"])));
    }
}
