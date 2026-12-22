.pragma library

// Plain-text helpers for the Security island's popup (`oyst-cli status summary --deep --json`).
// Everything the summary says is cut to length; nothing here is trusted as markup.

function _n(v) {
    if (v === null || v === undefined || v === "")
        return -1;
    var x = Number(v);
    return isFinite(x) && x >= 0 ? x : -1;
}

// The summary's schema this uQ reads (oysterAV's SUMMARY_SCHEMA; compat/family.toml's
// oyst-status level). A summary in a newer schema reads as unreadable, not as half-understood.
var SCHEMA = 1;

// Whether `d` is a summary this uQ can read: a state, and schema 1 (older oysterAVs send none).
function readable(d) {
    return !!d && typeof d === "object" && typeof d.state === "string"
        && (d.schema === undefined || d.schema === SCHEMA);
}

// True only when oysterAV says first-time setup has never been completed. A summary without the
// field (an older oysterAV) is taken as set up, so nothing is gated by guesswork.
function setupNeeded(s) {
    return !!s && s.setup_completed === false;
}

// What the island's own notification is about: {state, reasons}. oysterAV 0.28 tells people about a
// threat itself, with buttons, and says in `notify_state` and `notify_reasons` what is left to
// tell. An older oysterAV has no such fields, so it is the state itself.
function news(s) {
    if (!s)
        return { state: "", reasons: [] };
    var own = typeof s.notify_state === "string";
    var why = own ? s.notify_reasons : s.reasons;
    return {
        state: String((own ? s.notify_state : s.state) || ""),
        reasons: Array.isArray(why)
            ? why.slice(0, 6).map(function (r) { return String(r).slice(0, 120); }) : []
    };
}

// The running scan, from `scanning` and `scan_progress` ({percent 0-100, pack, message}), or null
// when none runs: {percent, known, pack}. `percent` is a whole number, -1 (`known` false) when
// this oysterAV doesn't say how far along it is, which the island shows as "scanning" alone.
function progress(s) {
    if (!s || s.scanning !== true)
        return null;
    var p = s.scan_progress;
    var pct = p && typeof p === "object" ? _n(p.percent) : -1;
    var pack = p && typeof p === "object" ? String(p.pack || "").replace(/[^A-Za-z0-9 _.-]/g, "").slice(0, 24) : "";
    pct = pct < 0 ? -1 : Math.min(100, Math.round(pct));
    return { percent: pct, known: pct >= 0, pack: pack };
}

// "Scanning", "Scanning 42%": the island's word while a scan runs.
function scanWord(pr) {
    return pr && pr.known ? "Scanning " + pr.percent + "%" : "Scanning";
}

// "just now", "3 hours ago", "2 days ago" from an age in hours.
function ago(hours) {
    var h = _n(hours);
    if (h < 0)
        return "never";
    if (h < 1)
        return "just now";
    if (h < 48)
        return Math.floor(h) + (Math.floor(h) === 1 ? " hour ago" : " hours ago");
    return Math.floor(h / 24) + " days ago";
}

// The label for a scan profile: "quick" -> "Quick scan".
function profileName(p) {
    var s = String(p || "").replace(/[^a-z]/g, "").slice(0, 16);
    return s === "" ? "Scan" : s.charAt(0).toUpperCase() + s.slice(1) + " scan";
}

// Rows of "what oysterAV knows": [{label, value, state}], state ok | warning | threat | muted.
function facts(s) {
    if (!s)
        return [];
    var rows = [];
    if (s.scanning === true)
        rows.push({ label: "Scan", value: "Running now", state: "muted" });
    var age = _n(s.last_scan_age_hours);
    rows.push({
        label: "Last scan",
        value: age < 0 ? "Never run" : ago(age) + " (" + profileName(s.last_scan_profile).toLowerCase() + ")",
        state: age < 0 ? "warning" : (String(s.last_scan_state) === "failed" ? "warning" : "ok")
    });
    var sig = _n(s.signature_age_hours);
    rows.push({
        label: "Virus signatures",
        value: sig < 0 ? "Not found" : (s.signatures_stale === true ? "Out of date, " + ago(sig) : "Up to date, " + ago(sig)),
        state: sig < 0 || s.signatures_stale === true ? "warning" : "ok"
    });
    var f = _n(s.open_findings);
    rows.push({
        label: "Open findings",
        value: f <= 0 ? "None" : String(Math.floor(f)),
        state: f > 0 ? "threat" : "ok"
    });
    var q = _n(s.quarantine_count);
    rows.push({ label: "Quarantine", value: q <= 0 ? "Empty" : Math.floor(q) + (q === 1 ? " file" : " files"), state: "muted" });
    return rows;
}

// A line with its first letter in capitals: oysterAV writes its reasons and details in lower case.
function sentence(t) {
    var s = String(t === null || t === undefined ? "" : t);
    return s.charAt(0).toUpperCase() + s.slice(1);
}

// oysterAV's reasons that a row of the popup already shows: the scan, findings and signature ones
// are the Last scan, Open findings and Virus signatures rows, and a check's warning is on its row.
var SHOWN_BY_ROWS = [/^virus signatures are \d+ hours old$/, /^no virus signatures found$/,
    /^\d+ unresolved findings? in the last scan$/, /^no scan has run yet$/, /^the last scan failed$/];

// The reasons no row shows (scanner errors, anything a newer oysterAV adds), as sentences, at most
// four. The popup lists these above its rows, so nothing is said twice.
function extraReasons(s) {
    var reasons = s && Array.isArray(s.reasons) ? s.reasons.slice(0, 8) : [];
    var details = (s && Array.isArray(s.checks) ? s.checks.slice(0, 8) : []).map(function (c) {
        return String(c && c.detail || "");
    });
    return reasons.map(function (r) { return String(r || "").slice(0, 200); }).filter(function (r) {
        if (r === "" || details.indexOf(r) >= 0)
            return false;
        return !SHOWN_BY_ROWS.some(function (re) { return re.test(r); });
    }).slice(0, 4).map(sentence);
}

// The longest label of the rows, so the labels share one column and the values line up.
function longestLabel(rows) {
    return (rows || []).reduce(function (a, r) {
        return String(r.label).length > a.length ? String(r.label) : a;
    }, "");
}

// `oyst-cli updates definitions --json`: {state "done" | "failed" | "old", message}. "old" is an
// oysterAV without that command (before 0.25.0).
function definitionsResult(code, out, err) {
    var d = null;
    try {
        d = JSON.parse(String(out || ""));
    } catch (e) {
    }
    if (/No such command/.test(String(err || "")))
        return { state: "old", message: "Update oysterAV to 0.25 or later to do this from here." };
    var msg = d && typeof d.message === "string" ? d.message.slice(0, 160) : "";
    if (code === 0 && d && d.ok === true)
        return { state: "done", message: sentence(msg) };
    return { state: "failed", message: sentence(msg || "The update didn't finish. Open oysterAV for details.") };
}

var CHECK_NAMES = { firewall: "Firewall", boot_guard: "Boot images", protection: "Tamper protection" };

// The system checks: [{label, value, state}]; unknown ones (not installed) say so quietly.
function checks(s) {
    var list = s && Array.isArray(s.checks) ? s.checks.slice(0, 8) : [];
    return list.map(function (c) {
        var id = String(c && c.id || "").replace(/[^a-z_]/g, "").slice(0, 24);
        var st = String(c && c.state);
        return {
            label: CHECK_NAMES[id] || "Check",
            value: sentence(String(c && c.detail || "").slice(0, 120)),
            state: st === "ok" ? "ok" : (st === "warning" ? "warning" : "muted")
        };
    });
}

// What oysterAV's root-owned policy file (/etc/oysterav/policy.toml) says: "on", "off", or "" when
// there is none (protection was never turned on, or this oysterAV has no tamper protection).
function policyState(text) {
    var m = /^protection\s*=\s*"(on|off)"\s*$/m.exec(String(text || "").slice(0, 4096));
    return m ? m[1] : "";
}

// The two things the island never hides: "missing" (oysterAV's program is gone while its policy
// still says protection is on, so nobody turned it off first) and "off" (oysterAV is installed,
// can guard itself, and protection isn't on). "" otherwise.
function alarm(missing, policy, summary) {
    if (missing)
        return policy === "on" ? "missing" : "";
    var list = summary && Array.isArray(summary.checks) ? summary.checks.slice(0, 8) : [];
    for (var i = 0; i < list.length; i++) {
        if (list[i] && String(list[i].id) === "protection")
            return policy === "on" ? "" : "off";
    }
    return "";
}

// The island's word and the notification for an alarm.
function alarmWord(a) {
    return a === "missing" ? "oysterAV missing" : (a === "off" ? "Protection is off" : "");
}
function alarmBody(a) {
    return a === "missing"
        ? "oysterAV was protecting this computer and its program is gone. If you didn't remove it, treat this as a warning. Click the Security island for what to do."
        : "oysterAV's tamper protection is off, so its scanners and settings aren't guarded. Click the Security island to turn it on.";
}
