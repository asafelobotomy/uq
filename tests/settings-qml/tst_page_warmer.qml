import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

TestCase {
    id: tc
    name: "PageWarmer"
    visible: true
    when: windowShown
    width: 400
    height: 300

    Component {
        id: cacheComp
        PageCache {
            width: 400
            height: 300
            keep: 64
        }
    }

    // A page that reads like a page model: busy until `done()`.
    Component {
        id: pageComp
        Item {
            property string name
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
        id: warmerComp
        PageWarmer {
            readWaitMs: 5000
        }
    }

    property var made: []

    function init() {
        tc.made = [];
    }

    function pages(ids) {
        return ids.map(id => ({ id: id, qml: id + ".qml", plugin: false }));
    }

    function setup(ids, order) {
        const cache = createTemporaryObject(cacheComp, tc);
        const warmer = createTemporaryObject(warmerComp, tc, {
            cache: cache,
            pages: tc.pages(ids),
            order: order || [],
            make: (page, parent, props) => {
                tc.made.push(page.id);
                return pageComp.incubateObject(parent, Object.assign({ name: page.id }, props), Qt.Asynchronous);
            }
        });
        return { cache: cache, warmer: warmer };
    }

    function item(cache, id) {
        const e = cache.entries.find(x => x.key === id);
        return e ? e.item : null;
    }

    function test_warms_one_page_at_a_time_most_used_first() {
        const s = setup(["a", "b", "c"], ["c"]);
        s.warmer.begin(0);
        tryVerify(() => s.cache.has("c", "c.qml"), 2000);
        compare(tc.made, ["c"], "the next waits until this one has read");
        verify(!item(s.cache, "c").visible, "warmed pages stay hidden");
        item(s.cache, "c").done();
        tryVerify(() => s.cache.has("a", "a.qml"), 2000);
        item(s.cache, "a").done();
        tryVerify(() => s.cache.has("b", "b.qml"), 2000);
        item(s.cache, "b").done();
        tryVerify(() => s.warmer.done, 2000);
        compare(tc.made, ["c", "a", "b"]);
    }

    function test_skips_pages_that_must_not_live_hidden_and_the_page_on_show() {
        const s = setup(["a", "network", "bluetooth"]);
        s.cache.show("a", "a.qml", parent => pageComp.createObject(parent));
        s.warmer.begin(0);
        tryVerify(() => s.warmer.done, 2000);
        compare(tc.made, []);
    }

    function test_prefetch_moves_a_page_to_the_front() {
        const s = setup(["a", "b", "c", "d"]);
        s.warmer.prefetch("d");
        tryVerify(() => s.cache.has("d", "d.qml"), 2000);
        compare(tc.made[0], "d");
        s.warmer.prefetch("network");
        s.warmer.prefetch("d");
        compare(tc.made.length, 1, "nothing new for a skipped or kept page");
    }

    function test_page_shown_while_being_made_is_not_made_twice() {
        const s = setup(["a"]);
        s.warmer.begin(0);
        tryVerify(() => tc.made.length === 1, 2000);
        s.warmer.claim("a");
        verify(s.cache.has("a", "a.qml"), "finished at once and kept");
        let second = 0;
        const shown = s.cache.show("a", "a.qml", parent => {
            second += 1;
            return pageComp.createObject(parent);
        });
        compare(second, 0);
        compare(shown, item(s.cache, "a"));
        verify(shown.visible);
    }

    function test_disabled_warms_nothing() {
        const s = setup(["a", "b"]);
        s.warmer.enabled = false;
        s.warmer.begin(0);
        s.warmer.prefetch("a");
        wait(100);
        compare(tc.made, []);
    }
}
