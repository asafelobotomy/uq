// Where the pages are shown. Pages stay alive, hidden, once made: going back to one shows what
// it last read at once instead of an empty page that loads from scratch. It then reads again in
// the background (its `refresh()`, when it has one), so whatever changed meanwhile (an app
// uninstalled, a setting changed elsewhere) replaces the old values a moment later: stale while
// it revalidates. PageWarmer makes the pages nobody has opened yet, in the background, and hands
// them over with `adopt()`, so most pages are ready before they are first asked for.
//
// A page that is made while it is asked for and is still reading (its models are busy, or a
// plugin page waits for its app) is not shown half-read: the page before it stays on screen
// until the new one has its answers, for at most `holdMs`, and then the new page fades in. So
// the empty rows that fill in a moment later are never seen.
//
// A page that must not stay alive while it is hidden declares `property bool keepAlive: false`
// (Bluetooth and Network answer pairing and password questions while they are open). Beyond
// `keep` pages, the one shown longest ago is closed.
import QtQuick
import org.kde.kirigami as Kirigami
import "pageload.js" as PageLoad

Item {
    id: cache

    /// How many pages stay alive, the shown one included.
    property int keep: 8
    /// How long a page that is still reading may keep the page before it on screen (ms); 0
    /// shows every page at once.
    property int holdMs: 400
    /// A page that was made or read this recently (ms) is not read again when it is shown (0
    /// reads every time).
    property int freshMs: 0
    /// The page on show, or null.
    readonly property Item currentItem: current ? current.item : null
    /// The id of the page on show ("" for none).
    readonly property string currentKey: current ? current.key : ""
    /// The ids of the pages kept, the one shown longest ago first (for tests).
    readonly property var keys: entries.map(e => e.key)

    /// `{key, tag, item, keepAlive, models, readAt, shown}`, the one shown longest ago first.
    property var entries: []
    property var current: null
    /// The page on screen while `current` is still reading (see holdMs), or null.
    property var leaving: null
    property double holdSince: 0

    /// Whether page `key` with file `tag` is kept.
    function has(key, tag) {
        return cache.entries.some(e => e.key === key && e.tag === tag);
    }

    /// Page `key` is about to be shown (the pointer rests on it in the sidebar): a kept page that
    /// hasn't read for `freshMs` reads again now, hidden, so it is up to date by the click and
    /// isn't read again then. Returns true when it was asked to.
    function revalidate(key) {
        const entry = cache.entries.find(e => e.key === key);
        if (!entry || entry === cache.current || typeof entry.item.refresh !== "function")
            return false;
        if (Date.now() - entry.readAt < cache.freshMs)
            return false;
        entry.readAt = Date.now();
        entry.item.refresh();
        return true;
    }

    /// Whether `item` (a kept page) still waits for its first answers.
    function loading(item) {
        const entry = cache.entries.find(e => e.item === item);
        return entry ? PageLoad.loading(entry) : false;
    }

    function track(key, tag, item, keepAlive) {
        item.x = 0;
        item.y = 0;
        item.width = Qt.binding(() => cache.width);
        item.height = Qt.binding(() => cache.height);
        const wants = keepAlive !== false && item.keepAlive !== false;
        return { key: key, tag: tag, item: item, keepAlive: wants, models: PageLoad.models(item), readAt: Date.now() };
    }

    /// Keep `item`, made in the background for page `key` (PageWarmer), without showing it. It
    /// goes in as the page shown longest ago, so it never pushes out a page the person used.
    function adopt(key, tag, item) {
        if (cache.has(key, tag) || item.keepAlive === false) {
            item.destroy();
            return false;
        }
        item.visible = false;
        cache.entries = [cache.track(key, tag, item, true)].concat(cache.entries);
        cache.trim();
        return true;
    }

    /// Show page `key`. A kept page with the same `tag` (the page's file, so an update to it
    /// loads the new one) is shown again and asked to `refresh()` unless it read only just now.
    /// Otherwise `create(parent)` makes it; it returns the item, or null when it couldn't.
    /// `keepAlive` false closes the page as soon as another is shown (a page that failed to
    /// load, say). Returns the item.
    function show(key, tag, create, keepAlive) {
        cache.finishHold();
        let entry = cache.entries.find(e => e.key === key);
        if (entry && entry.tag !== tag) {
            cache.drop(entry);
            entry = null;
        }
        const reused = entry !== null && entry !== undefined;
        if (!reused) {
            const item = create(cache);
            if (!item)
                return null;
            entry = cache.track(key, tag, item, keepAlive);
        }
        const previous = cache.current;
        const firstShow = entry.shown !== true;
        entry.shown = true;
        cache.entries = cache.entries.filter(e => e !== entry).concat([entry]);
        cache.current = entry;
        entry.item.opacity = 1;
        entry.item.visible = true;
        if (previous && previous !== entry) {
            // A page shown for the first time that is still reading waits behind the one on screen.
            if (firstShow && cache.holdMs > 0 && PageLoad.loading(entry)) {
                cache.leaving = previous;
                cache.holdSince = Date.now();
                entry.item.opacity = 0;
                holdTimer.start();
            } else {
                cache.hide(previous);
            }
        } else if (!previous && firstShow && cache.holdMs > 0 && PageLoad.loading(entry)) {
            // The first page of the window: fade it in once it has read, not row by row.
            cache.holdSince = Date.now();
            entry.item.opacity = 0;
            holdTimer.start();
        }
        cache.trim();
        if (reused && typeof entry.item.refresh === "function" && Date.now() - entry.readAt >= cache.freshMs) {
            entry.readAt = Date.now();
            entry.item.refresh();
        }
        return entry.item;
    }

    function hide(entry) {
        entry.item.visible = false;
        if (!entry.keepAlive)
            cache.drop(entry);
    }

    /// The page on show has read (or waited long enough): show it, hide the one before it.
    function finishHold() {
        holdTimer.stop();
        if (cache.current && cache.current.item.opacity < 1)
            fadeIn.restartOn(cache.current.item);
        if (cache.leaving) {
            const gone = cache.leaving;
            cache.leaving = null;
            if (gone !== cache.current)
                cache.hide(gone);
        }
    }

    /// Close every kept page for which `wanted(key, tag)` is false (pages gone from the list, or
    /// whose file changed). Returns true when the page on show was one of them.
    function retain(wanted) {
        let currentGone = false;
        for (const e of cache.entries.slice()) {
            if (wanted(e.key, e.tag))
                continue;
            if (e === cache.current)
                currentGone = true;
            cache.drop(e);
        }
        return currentGone;
    }

    /// Close every page, the one on show included.
    function clear() {
        for (const e of cache.entries.slice())
            cache.drop(e);
    }

    function drop(entry) {
        cache.entries = cache.entries.filter(e => e !== entry);
        if (cache.current === entry)
            cache.current = null;
        if (cache.leaving === entry)
            cache.leaving = null;
        entry.item.visible = false;
        entry.item.destroy();
    }

    function trim() {
        while (cache.entries.length > Math.max(1, cache.keep)) {
            const oldest = cache.entries.find(e => e !== cache.current && e !== cache.leaving);
            if (!oldest)
                return;
            cache.drop(oldest);
        }
    }

    // Checks each frame whether the page held back has read.
    Timer {
        id: holdTimer
        interval: 16
        repeat: true
        onTriggered: {
            const c = cache.current;
            if (!c || !PageLoad.loading(c) || Date.now() - cache.holdSince >= cache.holdMs)
                cache.finishHold();
        }
    }

    NumberAnimation {
        id: fadeIn
        function restartOn(item) {
            fadeIn.stop();
            fadeIn.target = item;
            fadeIn.from = item.opacity;
            fadeIn.start();
        }
        property: "opacity"
        to: 1
        duration: Kirigami.Units.shortDuration
        easing.type: Easing.OutCubic
        onStopped: if (fadeIn.target) fadeIn.target.opacity = 1
    }
}
