import QtQuick
import QtTest
import "../../shell/bar/work"
import "../../shell/logic/badges.js" as Badges

Item {
    width: 300
    height: 40

    Rectangle {
        id: tab
        width: 120
        height: 30
        Item { id: icon; x: 5; y: 5; width: 20; height: 20 }
        TabBadge { id: mark; iconItem: icon }
    }

    TestCase {
        name: "badges"
        when: windowShown

        function test_badge_is_found_by_desktop_id() {
            var all = { "org.telegram.desktop": { count: 3 }, "Kyko": { progress: 0.5 } };
            compare(Badges.badgeOf(all, "org.telegram.desktop").count, 3);
            compare(Badges.badgeOf(all, "kyko").progress, 0.5);
            compare(Badges.badgeOf(all, "kyko.desktop").progress, 0.5);
            compare(Badges.badgeOf(all, "other"), null);
            compare(Badges.badgeOf(null, "kyko"), null);
            compare(Badges.badgeOf(all, ""), null);
        }
        function test_count_and_progress_text() {
            compare(Badges.countText({ count: 7 }), "7");
            compare(Badges.countText({ count: 250 }), "99+");
            compare(Badges.countText({ count: 0 }), "");
            compare(Badges.countText(null), "");
            compare(Badges.progressOf({ progress: 0 }), 0);
            compare(Badges.progressOf({ progress: 4 }), 1);
            compare(Badges.progressOf({}), -1);
            compare(Badges.spoken({ count: 2, progress: 0.4 }), ", 2 new, 40% done");
            compare(Badges.spoken(null), "");
        }
        function test_only_a_new_call_for_attention_counts() {
            compare(Badges.newlyUrgent({}, { a: { urgent: true }, b: { count: 1 } }), ["a"]);
            compare(Badges.newlyUrgent({ a: { urgent: true } }, { a: { urgent: true } }), []);
            compare(Badges.newlyUrgent({ a: {} }, { a: { urgent: true } }), ["a"]);
        }
        function test_the_tab_shows_what_there_is() {
            var count = findChild(mark, "count"), track = findChild(mark, "progressTrack");
            mark.badge = null;
            compare(count.visible, false);
            compare(track.visible, false);
            mark.badge = { count: 12, progress: 0.5 };
            compare(count.visible, true);
            compare(track.visible, true);
            tryCompare(findChild(mark, "progressDone"), "width", track.width / 2);
            verify(count.x >= 0 && count.x + count.width <= tab.width);
            verify(count.y + count.height <= tab.height);
        }
    }
}
