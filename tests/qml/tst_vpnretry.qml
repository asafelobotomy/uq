import QtQuick
import QtTest
import "../../shell/logic/vpnretry.js" as Retry

TestCase {
    name: "vpnretry"

    function test_blip_keeps_last_answer_and_retries() {
        var r = Retry.failed(Retry.ok(), 1000, true);
        compare(r.streak, { fails: 1, since: 1000 });
        verify(r.retry);
        verify(!r.clear);
        r = Retry.failed(r.streak, 3000, true);
        compare(r.streak, { fails: 2, since: 1000 });
        verify(r.retry);
        verify(!r.clear);
    }

    function test_gives_up_after_quick_tries() {
        var s = Retry.ok(), now = 0, r;
        for (var i = 0; i < Retry.QUICK_TRIES; i++) {
            r = Retry.failed(s, now, true);
            verify(r.retry);
            s = r.streak;
            now += Retry.QUICK_MS;
        }
        r = Retry.failed(s, now, true);
        verify(!r.retry);
        verify(r.clear);
    }

    function test_gives_up_after_grace_even_with_tries_left() {
        var r = Retry.failed(Retry.ok(), 0, true);
        r = Retry.failed(r.streak, Retry.GRACE_MS, true);
        verify(!r.retry);
        verify(r.clear);
    }

    // A long outage (NetworkManager stopped, tailscale logged out) must fall back to the slow
    // poll: no quick retry ever again, however many slow-poll failures follow.
    function test_long_outage_never_retries_quickly_again() {
        var s = Retry.ok(), quick = 0;
        for (var t = 0; t < 600000; t += 1000) {
            var r = Retry.failed(s, t, true);
            s = r.streak;
            if (r.retry)
                quick++;
        }
        compare(quick, Retry.QUICK_TRIES);
    }

    function test_answer_starts_a_new_streak() {
        var r = Retry.failed(Retry.ok(), 0, true);
        r = Retry.failed(r.streak, 1, true);
        r = Retry.failed(r.streak, 2, true);
        verify(!r.retry);
        r = Retry.failed(Retry.ok(), 100000, true);
        compare(r.streak, { fails: 1, since: 100000 });
        verify(r.retry);
    }

    // No VPN on screen: nothing to keep, so no quick retries at all.
    function test_nothing_shown_means_no_quick_retry() {
        var r = Retry.failed(Retry.ok(), 0, false);
        verify(!r.retry);
        compare(r.streak.fails, 1);
    }

    function test_junk_streak_is_a_first_failure() {
        compare(Retry.failed(null, 5, true).streak, { fails: 1, since: 5 });
        compare(Retry.failed(undefined, 5, true).streak, { fails: 1, since: 5 });
    }
}
