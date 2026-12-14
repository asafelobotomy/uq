// Makes the pages nobody has opened yet, in the background, so they are ready (built and read)
// before they are first asked for. Once the window has shown its first page and settled, it makes
// one page at a time with an asynchronous incubator (the work is split across frames, so the
// window never stutters), waits for that page to finish reading before the next (so at most one
// page talks to uqd or runs an app's command at a time), and hands each to the PageCache.
//
// The pages the person used most go first (`order`), then the rest in sidebar order. `prefetch()`
// moves a page to the front at once: the sidebar calls it when the pointer rests on a page or
// the keyboard moves to one, so even a page not warmed yet is usually ready by the click (and a
// page already made reads again then, if its answers are old, instead of after the click).
// Pages that must not live hidden (`keepAlive: false`, see `skip`) are never made early.
import QtQuick
import "pageload.js" as PageLoad

Timer {
    id: warmer

    /// The PageCache the pages go into.
    property var cache: null
    /// `[{id, qml, plugin, …}]`: the sidebar's pages.
    property var pages: []
    /// Page ids to warm first, most wanted first (the pages opened most often).
    property var order: []
    /// `(page, parent, props) -> incubator|null`: starts making a page (Main.qml's makeIncubator).
    property var make: null
    /// Pages never made early: they answer questions (pairing, Wi-Fi passwords) while alive.
    property var skip: ["bluetooth", "network"]
    /// The longest one page may keep the next waiting while it reads (ms).
    property int readWaitMs: 4000
    /// False stops warming (`--no-prewarm`, and the screenshots run).
    property bool enabled: true

    /// The page being made: `{page, incubator}`; then `{page, entry, since}` while it reads.
    property var busy: null
    property var queue: []
    /// Every page has been made (or skipped).
    readonly property bool done: started && queue.length === 0 && busy === null
    property bool started: false

    /// Start warming, `delay` ms from now.
    function begin(delay) {
        if (!warmer.enabled)
            return;
        warmer.rebuild();
        warmer.started = true;
        warmer.interval = Math.max(16, delay);
        warmer.restart();
    }

    function rebuild() {
        const rank = id => {
            const i = warmer.order.indexOf(id);
            return i < 0 ? warmer.order.length : i;
        };
        const ids = warmer.pages.map(p => p.id).filter(id => !warmer.skip.includes(id));
        // Stable: equal ranks keep the sidebar's order.
        warmer.queue = ids.map((id, i) => ({ id: id, i: i })).sort((a, b) => rank(a.id) - rank(b.id) || a.i - b.i).map(x => x.id);
    }

    /// The person is about to open `id`: make it next, now.
    function prefetch(id) {
        if (!warmer.enabled || warmer.skip.includes(id))
            return;
        const page = warmer.pages.find(p => p.id === id);
        if (!page || !warmer.cache)
            return;
        // Already made: have it read again now if its answers are old, not after the click.
        if (warmer.cache.has(page.id, page.qml)) {
            warmer.cache.revalidate(page.id);
            return;
        }
        warmer.queue = [id].concat(warmer.queue.filter(q => q !== id));
        warmer.started = true;
        if (warmer.busy === null) {
            warmer.interval = 16;
            warmer.restart();
        }
    }

    /// Page `id` is being shown now: if it is still being made, finish it at once so the
    /// PageCache can take it instead of making a second one.
    function claim(id) {
        if (!warmer.busy || !warmer.busy.incubator || warmer.busy.page.id !== id)
            return;
        warmer.busy.incubator.forceCompletion();
    }

    function adopt(page, item) {
        if (!item)
            return null;
        if (!warmer.cache || !warmer.cache.adopt(page.id, page.qml, item))
            return null;
        return warmer.cache.entries.find(e => e.item === item) || null;
    }

    function next() {
        while (warmer.queue.length > 0) {
            const id = warmer.queue[0];
            warmer.queue = warmer.queue.slice(1);
            const page = warmer.pages.find(p => p.id === id);
            if (!page || !warmer.cache || warmer.cache.has(page.id, page.qml) || warmer.cache.currentKey === id)
                continue;
            const incubator = warmer.make ? warmer.make(page, warmer.cache, { visible: false, width: warmer.cache.width, height: warmer.cache.height }) : null;
            if (!incubator)
                continue;
            const job = { page: page, incubator: incubator };
            warmer.busy = job;
            if (incubator.status === Component.Ready) {
                warmer.made(job, incubator.object);
            } else {
                incubator.onStatusChanged = status => {
                    if (status === Component.Ready)
                        warmer.made(job, incubator.object);
                    else if (status === Component.Error && warmer.busy === job)
                        warmer.busy = null;
                };
            }
            return;
        }
    }

    function made(job, item) {
        if (warmer.busy !== job) {
            if (item)
                item.destroy();
            return;
        }
        // Shown meanwhile (made by the cache itself): this copy isn't needed.
        if (warmer.cache && warmer.cache.has(job.page.id, job.page.qml)) {
            item.destroy();
            warmer.busy = null;
            return;
        }
        const entry = warmer.adopt(job.page, item);
        warmer.busy = entry ? { page: job.page, entry: entry, since: Date.now() } : null;
    }

    interval: 120
    repeat: true
    running: false
    onTriggered: {
        if (!warmer.enabled) {
            warmer.stop();
            return;
        }
        warmer.interval = 50;
        const b = warmer.busy;
        if (b && b.incubator)
            return; // still being made
        if (b && b.entry) {
            if (PageLoad.loading(b.entry) && Date.now() - b.since < warmer.readWaitMs)
                return; // still reading
            warmer.busy = null;
        }
        warmer.next();
        if (warmer.busy === null && warmer.queue.length === 0)
            warmer.stop();
    }
}
