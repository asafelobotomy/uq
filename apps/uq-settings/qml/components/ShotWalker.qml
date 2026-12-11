// `--screenshots <dir>`: show each page and save it as <dir>/<page>.png, then quit (exit 1 when
// a built-in page didn't load). With `--shot-tabs` it walks every tab of every page instead, and
// each tab a screen at a time down to its end: <dir>/<page>--<n>-<tab>[-<m>].png, so the whole
// app can be looked over at the size it is judged at (1920x1080 unless `--shot-size`).
import QtQuick
import org.uq.settings

Timer {
    id: walker

    /// The sidebar's pages, `[{id, …}]`.
    property var pages: []
    /// The PageCache the pages are shown in.
    property var stack: null
    /// The window: its `failedPages` lists the built-in pages that failed to load.
    property var main: null
    property string dir: ""
    property bool allTabs: false

    readonly property var ids: walker.pages.map(p => p.id)
    property int pageAt: -1
    /// The SettingsPage on show and its tabs (empty for a page without tabs).
    property var settingsPage: null
    property var tabs: []
    property int tabAt: 0
    property int scrollAt: 0
    /// The file the next tick saves ("" for none), and whether the page still needs its tabs.
    property string pending: ""
    property bool resolveTabs: false

    interval: 700
    repeat: true

    /// The SettingsPage inside `item` (a plugin page wraps its own), or null.
    function findPage(item, depth) {
        if (!item || depth > 6)
            return null;
        if (item.tabList !== undefined && item.shownTabs !== undefined && typeof item.show === "function")
            return item;
        for (let i = 0; i < item.children.length; i++) {
            const found = walker.findPage(item.children[i], depth + 1);
            if (found)
                return found;
        }
        return null;
    }
    function slug(text) {
        return String(text).replace(/[^A-Za-z0-9]+/g, "-").replace(/^-|-$/g, "");
    }
    function tabFile() {
        const t = walker.tabs[walker.tabAt];
        const n = String(walker.tabAt + 1).padStart(2, "0");
        return walker.ids[walker.pageAt] + "--" + n + "-" + walker.slug(t.title) + (walker.scrollAt > 0 ? "-" + walker.scrollAt : "");
    }
    /// The current tab scrolled one more screen down; false at its end.
    function scrollOn() {
        const t = walker.tabs[walker.tabAt];
        const flick = t ? t.contentItem : null;
        if (!flick || flick.contentHeight === undefined || walker.scrollAt >= 8)
            return false;
        const step = Math.max(100, flick.height - 80);
        if (flick.contentY + flick.height >= flick.contentHeight - 2)
            return false;
        flick.contentY = Math.min(flick.contentY + step, flick.contentHeight - flick.height);
        walker.scrollAt += 1;
        return true;
    }
    function nextPage() {
        walker.pageAt += 1;
        if (walker.pageAt >= walker.ids.length) {
            walker.stop();
            const failed = walker.main ? walker.main.failedPages : [];
            if (failed.length > 0) {
                console.warn("uq-settings[SETTINGS-001] pages that didn't load: " + failed.join(", "));
                Qt.exit(1);
            } else {
                Qt.quit();
            }
            return;
        }
        App.showPage(walker.ids[walker.pageAt], "");
        walker.tabs = [];
        walker.resolveTabs = walker.allTabs;
        walker.pending = walker.allTabs ? "" : walker.ids[walker.pageAt];
    }

    onTriggered: {
        if (walker.pending !== "" && !App.grabWindow(walker.dir + "/" + walker.pending + ".png"))
            console.warn("uq-settings[SETTINGS-003] couldn't save " + walker.pending + ".png");
        walker.pending = "";
        if (walker.resolveTabs) {
            walker.resolveTabs = false;
            walker.settingsPage = walker.findPage(walker.stack ? walker.stack.currentItem : null, 0);
            walker.tabs = walker.settingsPage ? walker.settingsPage.shownTabs : [];
            walker.tabAt = 0;
            walker.scrollAt = 0;
            if (walker.tabs.length === 0) {
                walker.pending = walker.ids[walker.pageAt];
                return;
            }
            walker.settingsPage.show(walker.tabs[0]);
            walker.pending = walker.tabFile();
            return;
        }
        if (walker.tabs.length > 0) {
            if (walker.scrollOn()) {
                walker.pending = walker.tabFile();
                return;
            }
            if (walker.tabAt + 1 < walker.tabs.length) {
                walker.tabAt += 1;
                walker.scrollAt = 0;
                walker.settingsPage.show(walker.tabs[walker.tabAt]);
                walker.pending = walker.tabFile();
                return;
            }
        }
        walker.nextPage();
    }
}
