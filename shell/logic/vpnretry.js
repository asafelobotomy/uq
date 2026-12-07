.pragma library

// nmcli or tailscale answered with an error (NetworkManager restarting, tailscaled down or
// logged out). A blip shouldn't flash "no VPN", so a VPN on screen is kept and the tool asked
// again soon, but at most QUICK_TRIES times and within GRACE_MS. After that (or at once when no
// VPN is shown) the last answer is cleared and the tool is left to its ordinary poll until it
// answers again.
var QUICK_TRIES = 2;
var QUICK_MS = 2000;
var GRACE_MS = 10000;

// A run of failures: how many, and when the first was. ok() is "answering".
function ok() {
    return { fails: 0, since: 0 };
}

// After a failed run at `now`, with `shown` true while a VPN from this tool is on screen:
// {streak, retry, clear}. `retry`: run again in QUICK_MS. `clear`: forget the last answer.
function failed(streak, now, shown) {
    var first = !(streak && streak.fails > 0);
    var next = { fails: first ? 1 : streak.fails + 1, since: first ? now : streak.since };
    var giveUp = !shown || next.fails > QUICK_TRIES || now - next.since >= GRACE_MS;
    return { streak: next, retry: !giveUp, clear: giveUp };
}
