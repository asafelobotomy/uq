pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../core"
import "../logic/security.js" as Sec

// oysterAV's state for the Security island (`oyst-cli status summary --deep --json`: ok, warning or
// threat, with the reasons), read once for every screen's bar: one poll and one notification per
// change, however many screens show the island. Only while a Security island is on the bar: it reads
// when oysterAV's event log or policy file changes (a scan starts or ends, a finding is handled),
// and besides every minute for what neither tells (signatures ageing, the firewall), every 3 s
// while a scan runs and every 15 s while setup is pending. Each read starts oyst-cli, about a third
// of a second of CPU. While oyst-cli isn't installed it looks again every 5 minutes.
//
// Tamper protection: oysterAV's root-owned policy file says whether protection was turned on. When
// oyst-cli is gone while that file still says on, `alarm` is "missing"; when oysterAV is there
// and protection isn't on, it is "off" (security.js alarm). Each is logged once (SEC-001, SEC-002,
// for Settings, Problems) and sends one critical notification.
//
// "Update definitions & signatures" (the popup's row) runs `oyst-cli updates definitions --json`
// here, so it carries on when the popup closes: `definitions` is "", "running", "done", "failed"
// or "old" (an oysterAV without the command), with oysterAV's own words in `definitionsMessage`.
// A failure also sends a notification; either way the summary is read again when it ends.
//
// Notifications (`notify-send`): one when the state gets worse than the last one sent (without the
// threats oysterAV already told the person about itself: security.js news), and one
// when first-time setup is needed. If the notification server isn't up yet (it takes its name a
// few seconds after the shell starts) it tries again, every 10 s, up to 6 times.
Singleton {
    id: root

    readonly property bool wanted: BarLayout.placed("security")
    property var summary: null
    property bool failed: false
    // When oyst-cli last failed to start (not installed): looked for again after missingMs.
    property double missingAt: 0
    readonly property int missingMs: 300000
    // The worst state a notification has gone out for.
    property string notified: "ok"
    // Whether the "set up oysterAV" notification has gone out.
    property bool setupNotified: false
    property int retries: 0
    // shell.bar.options.security.notify: off, the island only shows the state.
    readonly property bool notify: (BarLayout.options.security || ({})).notify !== false

    // oyst-cli couldn't be started at the last look.
    property bool missing: false
    // "on", "off" or "" from oysterAV's policy file (UQ_OYST_POLICY names another file, for tests).
    property string policy: ""
    readonly property string alarm: setupNeeded ? "" : Sec.alarm(missing, policy, summary)
    // The alarm a notification has gone out for.
    property string alarmNotified: ""

    readonly property bool setupNeeded: Sec.setupNeeded(summary)
    readonly property string state: summary ? String(summary.state) : ""
    readonly property var reasons: summary && Array.isArray(summary.reasons)
        ? summary.reasons.slice(0, 6).map(function (r) { return String(r).slice(0, 120); }) : []
    // The running scan (security.js progress): null when none runs.
    readonly property var scan: Sec.progress(summary)
    readonly property bool scanning: scan !== null && !setupNeeded

    // Once setup has run, a later need for it is news again.
    onSetupNeededChanged: {
        if (!setupNeeded)
            setupNotified = false;
    }
    onWantedChanged: if (wanted) refresh()
    onAlarmChanged: {
        if (alarm === "missing")
            console.warn("uq[SEC-001] oysterAV is missing while its protection is on");
        else if (alarm === "off")
            console.warn("uq[SEC-002] oysterAV's tamper protection is off");
        else
            alarmNotified = "";
        maybeNotify();
    }

    property FileView policyFile: FileView {
        path: Quickshell.env("UQ_OYST_POLICY") || "/etc/oysterav/policy.toml"
        watchChanges: true
        printErrors: false
        onFileChanged: {
            reload();
            root.changed();
        }
        onLoaded: root.policy = Sec.policyState(text())
        onLoadFailed: root.policy = ""
    }

    // oysterAV's event log: watched, never read here.
    property FileView eventLog: FileView {
        path: Quickshell.env("HOME") + "/.local/share/oysterav/events.db"
        preload: false
        watchChanges: true
        printErrors: false
        onFileChanged: root.changed()
    }
    // One read a second after the first of a burst of changes; a running scan is polled anyway.
    function changed() {
        if (!scanning && !afterChange.running)
            afterChange.start();
    }
    property Timer afterChange: Timer {
        interval: 1000
        onTriggered: root.refresh()
    }

    function rank(s) {
        return s === "threat" ? 2 : (s === "warning" ? 1 : 0);
    }

    // One notification when the state gets worse than the last one sent; fixed wording, reasons
    // cleaned to plain words so they can't look like options.
    function maybeNotify() {
        if (!notify)
            return;
        if (alarm !== "" && alarmNotified !== alarm) {
            if (notifier.running)
                return;
            notifier.command = ["notify-send", "--app-name=oysterAV", "--icon=security-low",
                "--urgency", "critical", "Security: " + Sec.alarmWord(alarm), Sec.alarmBody(alarm)];
            notifier.target = "alarm:" + alarm;
            notifier.running = true;
            return;
        }
        if (missing)
            return;
        if (setupNeeded) {
            if (setupNotified || notifier.running)
                return;
            notifier.command = ["notify-send", "--app-name=oysterAV", "--icon=security-low",
                "--urgency", "normal", "Security: setup needed",
                "oysterAV's first-time setup hasn't been run. Click the Security island to run it."];
            notifier.target = "setup";
            notifier.running = true;
            return;
        }
        var news = Sec.news(summary);
        if (news.state === "" || rank(news.state) <= rank(notified)) {
            if (news.state !== "" && rank(news.state) < rank(notified))
                notified = news.state;
            return;
        }
        if (notifier.running)
            return;
        var body = news.reasons.join(". ").replace(/[^A-Za-z0-9 ,.'()\/-]/g, " ").slice(0, 200);
        if (!/^[A-Za-z0-9]/.test(body))
            body = "Open Settings, Security for details.";
        notifier.command = ["notify-send", "--app-name=oysterAV", "--icon=security-low",
            "--urgency", news.state === "threat" ? "critical" : "normal",
            news.state === "threat" ? "Security: threat found" : "Security: needs attention", body];
        notifier.target = news.state;
        notifier.running = true;
    }

    property Process notifier: Process {
        property string target: "ok"
        onExited: function (code) {
            if (code === 0) {
                root.retries = 0;
                if (target.indexOf("alarm:") === 0) {
                    root.alarmNotified = target.slice(6);
                    root.maybeNotify();
                } else if (target === "setup") {
                    root.setupNotified = true;
                } else {
                    root.notified = target;
                }
            } else if (root.retries < 6) {
                root.retries += 1;
                root.retry.restart();
            }
        }
    }
    property Timer retry: Timer {
        interval: 10000
        onTriggered: root.maybeNotify()
    }

    property Process poll: Process {
        id: poll
        property bool didStart: false
        command: ["oyst-cli", "status", "summary", "--deep", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var d = JSON.parse(text);
                    if (Sec.readable(d)) {
                        root.summary = d;
                        root.failed = false;
                        root.missing = false;
                        root.maybeNotify();
                        return;
                    }
                } catch (e) {
                }
                root.failed = true;
            }
        }
        onStarted: didStart = true
        // oyst-cli failing hides the island; not installed, it is looked for again in 5 minutes.
        onExited: function (code) {
            if (code !== 0)
                root.failed = true;
        }
        onRunningChanged: {
            if (running)
                return;
            if (!didStart) {
                root.failed = true;
                root.missing = true;
                root.missingAt = Date.now();
            }
            didStart = false;
        }
    }

    property string definitions: ""
    property string definitionsMessage: ""
    function updateDefinitions() {
        if (defsRun.running)
            return;
        definitions = "running";
        definitionsMessage = "";
        defsRun.running = true;
    }
    // Done once it has exited and both its outputs have ended, whichever comes last.
    property Process defsRun: Process {
        id: defsRun
        property int code: -1
        property int ends: 0
        command: ["oyst-cli", "updates", "definitions", "--json"]
        stdout: StdioCollector {
            id: defsOut
            onStreamFinished: defsRun.ended()
        }
        stderr: StdioCollector {
            id: defsErr
            onStreamFinished: defsRun.ended()
        }
        onExited: function (code) {
            defsRun.code = code;
            defsRun.ended();
        }
        // Never started (no oyst-cli): no stream ends and it never exits, so it ends here.
        property bool didStart: false
        onStarted: didStart = true
        onRunningChanged: {
            if (running)
                return;
            if (!didStart)
                finish();
            didStart = false;
        }
        function ended() {
            ends += 1;
            if (ends === 3)
                finish();
        }
        function finish() {
            var r = Sec.definitionsResult(code, defsOut.text, defsErr.text);
            root.definitions = r.state;
            root.definitionsMessage = r.message;
            code = -1;
            ends = 0;
            if (r.state !== "done")
                Quickshell.execDetached(["notify-send", "--app-name=oysterAV", "--icon=security-low",
                    "Security: definitions not updated", r.message.replace(/[^A-Za-z0-9 ,.'()\/:-]/g, " ")]);
            root.refresh();
        }
    }

    function refresh() {
        if (!wanted || poll.running)
            return;
        if (missingAt > 0 && Date.now() - missingAt < missingMs)
            return;
        missingAt = 0;
        policyFile.reload();
        poll.running = true;
    }
    // Ask again soon (a scan started from the popup shows up in the summary a moment later).
    function refreshSoon() {
        afterScan.restart();
    }

    Component.onCompleted: refresh()
    property Timer ticker: Timer {
        interval: root.scanning ? 3000 : (root.setupNeeded ? 15000 : 60000)
        running: root.wanted
        repeat: true
        onTriggered: root.refresh()
    }
    property Timer afterScan: Timer {
        interval: 4000
        onTriggered: root.refresh()
    }
}
