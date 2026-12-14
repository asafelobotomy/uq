// `--bench-pages`: open every page twice (first visit, then again) as a person would, and print
// for each `uq-settings-bench {json}`: how long opening took on the Qt thread (`showMs`), until
// the next frame was drawn (`frameMs`), until the page was on screen with its answers
// (`readyMs`), and for how long a half-read page was visible (`visibleLoadingMs`, the backend
// loading a person would see; a page that was kept, and shows its last answers while it reads
// again, counts under `revalidateMs` instead). With `--bench-shots DIR` each page is also saved
// as shown on the second visit, to compare against a run with `--no-prewarm`. Waits for PageWarmer first, unless `--no-prewarm`. Then quits.
import QtQuick
import org.uq.settings

Timer {
    id: bench

    property var pages: []
    property var stack: null
    property var main: null
    property var warmer: null

    property int pass: 0
    property int at: -1
    property var row: null
    property double waitSince: 0
    property bool frameSeen: false
    property int keptSeen: 0

    interval: 5
    repeat: true

    /// This process's resident memory in KiB (needs QML_XHR_ALLOW_FILE_READ=1; -1 without).
    function rssKb() {
        try {
            const x = new XMLHttpRequest();
            x.open("GET", "file:///proc/self/statm", false);
            x.send();
            return Math.round(Number(String(x.responseText).split(" ")[1]) * 4);
        } catch (e) {
            return -1;
        }
    }

    function log(o) {
        console.log("uq-settings-bench " + JSON.stringify(o));
    }

    function open() {
        const page = bench.pages[bench.at];
        bench.frameSeen = false;
        const kept = bench.stack.has(page.id, page.qml);
        const t0 = Date.now();
        App.showPage(page.id, "");
        // A page already on show (or kept, with nothing new to draw) still gets its frame.
        bench.main.update();
        bench.row = { pass: bench.pass, page: page.id, plugin: page.plugin === true, kept: kept, t0: t0, showMs: Date.now() - t0, frameMs: -1, readyMs: -1, visibleLoadingMs: 0, revalidateMs: 0, lastSample: Date.now() };
    }

    function settled() {
        const item = bench.stack.currentItem;
        if (!item)
            return true;
        return bench.stack.leaving === null && item.opacity >= 1 && !bench.stack.loading(item);
    }

    property Connections frames: Connections {
        target: bench.main
        function onFrameSwapped() {
            bench.frameSeen = true;
        }
    }

    onTriggered: {
        if (bench.at < 0) {
            // Let the warmer finish, as a person who opens Settings and looks around would.
            if (bench.waitSince === 0)
                bench.waitSince = Date.now();
            // Memory as each page is warmed: what keeping it costs.
            const keys = bench.stack.keys;
            if (keys.length !== bench.keptSeen) {
                bench.keptSeen = keys.length;
                bench.log({ warmed: keys[0], kept: keys.length, rssKb: bench.rssKb() });
            }
            const warming = bench.warmer && bench.warmer.enabled && !bench.warmer.done;
            if (warming && Date.now() - bench.waitSince < 90000)
                return;
            bench.log({ warmedMs: Date.now() - bench.waitSince, kept: bench.stack.keys.length, rssKb: bench.rssKb() });
            bench.at = 0;
            bench.pass = 1;
            bench.open();
            return;
        }
        const r = bench.row;
        const now = Date.now();
        const item = bench.stack.currentItem;
        if (item && item.opacity > 0.01 && bench.stack.loading(item)) {
            if (r.kept)
                r.revalidateMs += now - r.lastSample;
            else
                r.visibleLoadingMs += now - r.lastSample;
        }
        r.lastSample = now;
        if (r.frameMs < 0 && bench.frameSeen)
            r.frameMs = now - r.t0;
        if (r.frameMs < 0 || (!bench.settled() && now - r.t0 < 10000))
            return;
        r.readyMs = now - r.t0;
        if (r.pass === 2 && App.benchShots !== "" && !App.grabWindow(App.benchShots + "/" + r.page + ".png"))
            console.warn("uq-settings[SETTINGS-003] couldn't save " + r.page + ".png");
        delete r.t0;
        delete r.lastSample;
        bench.log(r);
        bench.at += 1;
        if (bench.at >= bench.pages.length) {
            if (bench.pass >= 2) {
                bench.log({ done: true, kept: bench.stack.keys.length, rssKb: bench.rssKb() });
                bench.stop();
                Qt.quit();
                return;
            }
            bench.pass += 1;
            bench.at = 0;
        }
        bench.open();
    }
}
