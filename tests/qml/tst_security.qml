import QtQuick
import QtTest
import "../../shell/logic/security.js" as S

TestCase {
    name: "security"

    function test_readable_only_in_a_schema_it_knows() {
        verify(S.readable({ state: "ok", schema: 1 }));
        verify(S.readable({ state: "ok" }), "an older oysterAV sends no schema");
        verify(!S.readable({ state: "ok", schema: 2 }));
        verify(!S.readable({ schema: 1 }));
        verify(!S.readable(null));
    }

    function test_news_leaves_out_what_oysterav_told() {
        var s = { state: "threat", reasons: ["1 threat is waiting for your choice"],
            notify_state: "warning", notify_reasons: ["Virus signatures are 3 days old"] };
        compare(S.news(s).state, "warning");
        compare(S.news(s).reasons, ["Virus signatures are 3 days old"]);
        compare(S.news({ state: "threat", reasons: ["x"], notify_state: "ok" }).reasons, []);
        compare(S.news({ state: "threat", reasons: ["x"] }).state, "threat", "an older oysterAV");
        compare(S.news({ state: "threat", reasons: ["x"] }).reasons, ["x"]);
        compare(S.news(null).state, "");
    }

    function test_ago() {
        compare(S.ago(null), "never");
        compare(S.ago(0.2), "just now");
        compare(S.ago(1), "1 hour ago");
        compare(S.ago(5.9), "5 hours ago");
        compare(S.ago(72), "3 days ago");
    }

    function test_facts_stale() {
        var rows = S.facts({ scanning: false, last_scan_age_hours: 3, last_scan_profile: "quick",
            last_scan_state: "done", open_findings: 2, signature_age_hours: 70, signatures_stale: true,
            quarantine_count: 1 });
        compare(rows.map(function (r) { return r.label; }),
                ["Last scan", "Virus signatures", "Open findings", "Quarantine"]);
        compare(rows[0].value, "3 hours ago (quick scan)");
        compare(rows[1].value, "Out of date, 2 days ago");
        compare(rows[1].state, "warning");
        compare(rows[2].state, "threat");
        compare(rows[3].value, "1 file");
    }

    function test_facts_never_scanned_and_scanning() {
        var rows = S.facts({ scanning: true, last_scan_age_hours: null, signature_age_hours: 2,
            signatures_stale: false, open_findings: 0, quarantine_count: 0 });
        compare(rows[0].value, "Running now");
        compare(rows[1].value, "Never run");
        compare(rows[2].value, "Up to date, 2 hours ago");
        compare(rows[3].value, "None");
    }

    function test_checks_are_cut_and_named() {
        var c = S.checks({ checks: [{ id: "firewall", state: "warning", detail: "x".repeat(300) },
                                    { id: "boot_guard", state: "unknown", detail: "not installed" },
                                    { id: "<b>", state: "ok", detail: "fine" }] });
        compare(c[0].label, "Firewall");
        compare(c[0].value.length, 120);
        compare(c[1].state, "muted");
        compare(c[2].label, "Check");
        compare(S.checks(null), []);
        compare(S.facts(null), []);
    }

    function test_setup_needed_only_on_an_explicit_false() {
        compare(S.setupNeeded({ setup_completed: false }), true);
        compare(S.setupNeeded({ setup_completed: true }), false);
        compare(S.setupNeeded({ state: "ok" }), false, "an older oysterAV that doesn't say");
        compare(S.setupNeeded(null), false);
    }

    function test_progress() {
        compare(S.progress(null), null);
        compare(S.progress({ scanning: false, scan_progress: { percent: 50 } }), null);
        var p = S.progress({ scanning: true, scan_progress: { percent: 41.6, pack: "clamav" } });
        compare(p.percent, 42);
        compare(p.known, true);
        compare(p.pack, "clamav");
        compare(S.scanWord(p), "Scanning 42%");
        // An older oysterAV doesn't say how far along it is.
        var old = S.progress({ scanning: true });
        compare(old.known, false);
        compare(S.scanWord(old), "Scanning");
        compare(S.progress({ scanning: true, scan_progress: { percent: 400 } }).percent, 100);
        compare(S.progress({ scanning: true, scan_progress: { percent: -3 } }).known, false);
        compare(S.progress({ scanning: true, scan_progress: { pack: "<b>x</b>" } }).pack, "bxb");
    }

    function test_policy_state() {
        compare(S.policyState('# note\nprotection = "on"\nchanged_by = "al"\n'), "on");
        compare(S.policyState('protection = "off"\n'), "off");
        compare(S.policyState(''), "");
        compare(S.policyState('off_reason = "protection = on"\n'), "");
    }

    function test_alarm_missing_only_when_protection_was_on() {
        compare(S.alarm(true, "on", null), "missing");
        compare(S.alarm(true, "off", null), "", "turned off first, then removed: no alarm");
        compare(S.alarm(true, "", null), "", "never protected");
    }

    function test_alarm_off_only_when_oysterav_can_guard() {
        var guarded = { state: "warning", checks: [{ id: "protection", state: "warning", detail: "x" }] };
        compare(S.alarm(false, "off", guarded), "off");
        compare(S.alarm(false, "", guarded), "off");
        compare(S.alarm(false, "on", guarded), "", "on with a problem is an ordinary warning");
        compare(S.alarm(false, "", { state: "ok", checks: [] }), "", "an older oysterAV has no guard");
        compare(S.alarmWord("missing"), "oysterAV missing");
        compare(S.alarmWord("off"), "Protection is off");
    }

    function test_extra_reasons_skip_what_rows_show() {
        var s = { reasons: ["virus signatures are 75 hours old", "the last scan had scanner errors",
                            "virus signatures are 3 days old; an update was started",
                            "2 unresolved findings in the last scan", "no scan has run yet"],
                  checks: [{ id: "protection", state: "warning",
                             detail: "virus signatures are 3 days old; an update was started" }] };
        compare(S.extraReasons(s), ["The last scan had scanner errors"]);
        compare(S.extraReasons(null), []);
        compare(S.checks(s)[0].value, "Virus signatures are 3 days old; an update was started");
    }

    function test_longest_label() {
        compare(S.longestLabel([{ label: "Firewall" }, { label: "Tamper protection" }]), "Tamper protection");
        compare(S.longestLabel([]), "");
    }

    function test_definitions_result() {
        var r = S.definitionsResult(0, '{"ok":true,"message":"definitions and signatures are up to date (4 of 4 sets)"}', "");
        compare(r.state, "done");
        compare(r.message, "Definitions and signatures are up to date (4 of 4 sets)");
        r = S.definitionsResult(2, '{"ok":false,"message":"Some definitions did not update: yara"}', "");
        compare(r.state, "failed");
        compare(r.message, "Some definitions did not update: yara");
        r = S.definitionsResult(2, "", "Error: No such command 'definitions'.");
        compare(r.state, "old");
        compare(S.definitionsResult(-1, "", "").state, "failed", "oyst-cli didn't start");
        verify(S.definitionsResult(-1, "", "").message.length > 0);
    }
}
