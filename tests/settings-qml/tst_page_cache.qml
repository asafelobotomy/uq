import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

TestCase {
    id: tc
    name: "PageCache"
    visible: true
    when: windowShown
    width: 400
    height: 300

    Component {
        id: cacheComp
        PageCache {
            width: 400
            height: 300
            keep: 3
        }
    }

    // A page that counts how often it was asked to read again.
    Component {
        id: pageComp
        Item {
            property string name
            property int refreshes: 0
            property int loaded: 0
            function refresh() {
                refreshes += 1;
            }
            Component.onCompleted: loaded += 1
        }
    }

    // A page that reads like a page model: busy until `done()`.
    Component {
        id: readingComp
        Item {
            property int refreshes: 0
            function refresh() {
                refreshes += 1;
            }
            QtObject {
                id: model
                property string stateJson: ""
                property bool busy: true
            }
            function done() {
                model.busy = false;
            }
        }
    }

    Component {
        id: closedComp
        Item {
            property bool keepAlive: false
        }
    }

    property int made: 0

    function maker(name) {
        return parent => {
            tc.made += 1;
            return pageComp.createObject(parent, { name: name });
        };
    }

    function init() {
        tc.made = 0;
    }

    function test_new_page_fills_and_shows() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "a.qml", maker("a"));
        verify(a);
        compare(cache.currentItem, a);
        compare(cache.currentKey, "a");
        verify(a.visible);
        compare(a.width, 400);
        compare(a.height, 300);
        compare(a.refreshes, 0, "a new page reads on its own; no refresh");
        cache.width = 500;
        compare(a.width, 500);
    }

    function test_going_back_shows_the_kept_page_and_refreshes_it() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "a.qml", maker("a"));
        const b = cache.show("b", "b.qml", maker("b"));
        verify(!a.visible, "the page left is hidden");
        verify(b.visible);
        const again = cache.show("a", "a.qml", maker("a"));
        compare(again, a, "the same page, not a new one");
        compare(tc.made, 2);
        verify(a.visible);
        verify(!b.visible);
        compare(a.refreshes, 1, "shown again: it reads again in the background");
        compare(cache.keys, ["b", "a"]);
    }

    function test_oldest_page_is_closed_past_keep() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "a.qml", maker("a"));
        cache.show("b", "b.qml", maker("b"));
        cache.show("c", "c.qml", maker("c"));
        compare(cache.keys, ["a", "b", "c"]);
        cache.show("a", "a.qml", maker("a"));
        cache.show("d", "d.qml", maker("d"));
        compare(cache.keys, ["c", "a", "d"], "b was shown longest ago");
        compare(tc.made, 4);
        cache.show("b", "b.qml", maker("b"));
        compare(tc.made, 5, "b is made again");
        compare(cache.keys, ["a", "d", "b"]);
        verify(!a.visible);
    }

    function test_changed_file_makes_a_new_page() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "v1/Page.qml", maker("a"));
        cache.show("b", "b.qml", maker("b"));
        const a2 = cache.show("a", "v2/Page.qml", maker("a"));
        verify(a2 !== a);
        compare(a2.refreshes, 0);
        compare(tc.made, 3);
        compare(cache.keys, ["b", "a"]);
    }

    function test_page_that_says_keepAlive_false_is_closed_when_left() {
        const cache = createTemporaryObject(cacheComp, tc);
        cache.show("net", "net.qml", parent => closedComp.createObject(parent));
        cache.show("b", "b.qml", maker("b"));
        compare(cache.keys, ["b"]);
        cache.show("net", "net.qml", parent => {
            tc.made += 1;
            return closedComp.createObject(parent);
        });
        compare(tc.made, 2, "made again, not kept");
    }

    function test_keepAlive_argument_false_is_not_kept() {
        const cache = createTemporaryObject(cacheComp, tc);
        cache.show("broken", "x.qml", maker("broken"), false);
        cache.show("b", "b.qml", maker("b"));
        compare(cache.keys, ["b"]);
    }

    function test_retain_closes_pages_gone_from_the_list() {
        const cache = createTemporaryObject(cacheComp, tc);
        cache.show("crumbs", "/usr/share/uq/settings/pages/crumbs/Page.qml", maker("crumbs"));
        cache.show("b", "b.qml", maker("b"));
        verify(!cache.retain((key, tag) => key !== "crumbs"), "the page on show stays");
        compare(cache.keys, ["b"]);
        verify(cache.retain((key, tag) => false), "the page on show went");
        compare(cache.keys, []);
        compare(cache.currentItem, null);
    }

    function test_create_failing_keeps_the_page_on_show() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "a.qml", maker("a"));
        compare(cache.show("b", "b.qml", parent => null), null);
        compare(cache.currentItem, a);
        verify(a.visible);
    }

    function test_adopted_page_is_kept_hidden_and_shown_without_a_second_make() {
        const cache = createTemporaryObject(cacheComp, tc);
        const a = cache.show("a", "a.qml", maker("a"));
        const w = pageComp.createObject(cache, { name: "w" });
        verify(cache.adopt("w", "w.qml", w));
        verify(!w.visible, "kept hidden");
        compare(cache.keys, ["w", "a"], "goes in as the page shown longest ago");
        verify(cache.has("w", "w.qml"));
        verify(!cache.has("w", "other.qml"));
        compare(cache.show("w", "w.qml", maker("w")), w);
        compare(tc.made, 1, "the adopted page was used");
        verify(w.visible && !a.visible);
        const again = pageComp.createObject(cache, { name: "w2" });
        verify(!cache.adopt("w", "w.qml", again), "a second copy is refused");
    }

    function test_adopt_refuses_pages_that_must_not_stay_alive() {
        const cache = createTemporaryObject(cacheComp, tc);
        verify(!cache.adopt("net", "net.qml", closedComp.createObject(cache)));
        compare(cache.keys, []);
    }

    function test_fresh_page_is_not_read_again() {
        const cache = createTemporaryObject(cacheComp, tc, { freshMs: 60000 });
        const a = cache.show("a", "a.qml", maker("a"));
        cache.show("b", "b.qml", maker("b"));
        cache.show("a", "a.qml", maker("a"));
        compare(a.refreshes, 0, "read a moment ago");
    }

    function test_page_still_reading_waits_behind_the_one_on_show() {
        const cache = createTemporaryObject(cacheComp, tc, { holdMs: 5000 });
        const a = cache.show("a", "a.qml", maker("a"));
        const r = cache.show("r", "r.qml", parent => readingComp.createObject(parent));
        compare(cache.currentItem, r);
        verify(cache.loading(r));
        compare(r.opacity, 0, "not shown half-read");
        verify(a.visible, "the page before stays on screen");
        r.done();
        tryVerify(() => !a.visible, 1000, "hidden once the new page has read");
        tryCompare(r, "opacity", 1, 1000);
    }

    function test_page_reading_too_long_is_shown_after_holdMs() {
        const cache = createTemporaryObject(cacheComp, tc, { holdMs: 100 });
        const a = cache.show("a", "a.qml", maker("a"));
        const r = cache.show("r", "r.qml", parent => readingComp.createObject(parent));
        tryCompare(r, "opacity", 1, 1000);
        verify(!a.visible);
        verify(cache.loading(r), "still reading, shown with its own states");
    }

    function test_kept_page_is_shown_at_once_even_while_it_reads_again() {
        const cache = createTemporaryObject(cacheComp, tc, { holdMs: 5000 });
        const r = cache.show("r", "r.qml", parent => readingComp.createObject(parent));
        r.done();
        tryCompare(r, "opacity", 1, 1000);
        cache.show("b", "b.qml", maker("b"));
        cache.show("r", "r.qml", parent => readingComp.createObject(parent));
        compare(r.opacity, 1, "it has its last answers: no wait");
        verify(r.visible);
    }

    function test_switching_during_a_hold_ends_it() {
        const cache = createTemporaryObject(cacheComp, tc, { holdMs: 5000 });
        const a = cache.show("a", "a.qml", maker("a"));
        const r = cache.show("r", "r.qml", parent => readingComp.createObject(parent));
        const b = cache.show("b", "b.qml", maker("b"));
        verify(b.visible);
        verify(!a.visible);
        verify(!r.visible);
        compare(cache.leaving, null);
    }

    function test_revalidate_reads_a_hidden_stale_page_once() {
        const cache = createTemporaryObject(cacheComp, tc, { freshMs: 60000 });
        const a = cache.show("a", "a.qml", maker("a"));
        cache.show("b", "b.qml", maker("b"));
        verify(!cache.revalidate("a"), "read a moment ago");
        cache.freshMs = 0;
        verify(cache.revalidate("a"));
        compare(a.refreshes, 1);
        verify(!cache.revalidate("b"), "not the page on show");
        verify(!cache.revalidate("nope"));
        cache.freshMs = 60000;
        cache.show("a", "a.qml", maker("a"));
        compare(a.refreshes, 1, "not read again at the click");
    }
}
