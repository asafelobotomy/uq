// The words on the Problems page: times, who logged a problem, and what a problem is called.

/// "Today, 11:02", "Yesterday, 23:10" or the date and time of unix time `t`, seen at `now` (a Date).
function when(t, now) {
    const d = new Date(t * 1000);
    const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
    const time = Qt.formatTime(d, "hh:mm");
    if (d.toDateString() === now.toDateString())
        return "Today, " + time;
    if (d.toDateString() === yesterday.toDateString())
        return "Yesterday, " + time;
    return d.toLocaleDateString(Qt.locale(), 1) + ", " + time; // 1: Locale.ShortFormat
}

/// When something happened, and how often when it was more than once (`{time, first, count}`).
function timesText(p, now) {
    if (!(p.count > 1))
        return when(p.time, now);
    const inText = t => when(t, now).replace(/^[TY]/, c => c.toLowerCase());
    return p.count + " times, last " + inText(p.time) + " (first " + inText(p.first) + ")";
}

/// Who logged it, in plain words.
function sourceName(s) {
    switch (s) {
    case "uqd": // jargon-ok: a source id from the log, mapped to plain words
        return "uQ's settings service";
    case "shell":
        return "the shell";
    case "lock":
        return "the lock screen";
    case "settings":
        return "Settings";
    case "computer":
        return "this computer";
    case "uqlip":
        return "clipboard history";
    case "uqpad":
        return "controller support";
    case "notifd":
        return "notifications";
    }
    return String(s);
}

function capital(s) {
    return s.charAt(0).toUpperCase() + s.slice(1);
}

/// What a problem is called: with the app's name in it when it is about one app.
function titleOf(p) {
    const name = sourceName(p.source);
    switch (p.code) {
    case "SYS-003":
        return name + " was closed because memory ran out";
    case "SYS-010":
        return capital(name) + " kept stopping";
    case "CRASH-006":
        return name + " crashed";
    }
    return p.title ? String(p.title) : String(p.code);
}

/// The code lists' text without its Markdown backticks.
function plain(s) {
    return String(s || "").replace(/`/g, "");
}

/// "3 problems hidden".
function hiddenText(n) {
    return n === 1 ? "1 problem hidden" : n + " problems hidden";
}
