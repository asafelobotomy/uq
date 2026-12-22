// The shell's scroll bar (core/ScrollHint): there while there is more than fits, as wide as the
// user chose, draggable, and hidden while nothing scrolls only when they asked for that.
import QtQuick
import QtTest
import "../../shell/core"

Item {
    id: root
    width: 300
    height: 300

    Flickable {
        id: flick
        width: 200
        height: 200
        contentHeight: 1000
        ScrollHint {
            id: bar
            parent: flick
            flick: flick
        }
    }

    TestCase {
        name: "ScrollHint"
        when: windowShown

        function cleanup() {
            Theme.apply({});
            flick.contentHeight = 1000;
            flick.contentY = 0;
        }

        function test_thin_and_there_without_scrolling() {
            compare(bar.width, 4);
            compare(bar.x, 196);
            verify(bar.visible);
            wait(1200);
            compare(bar.opacity, 1);
            compare(bar.room, 8);
        }

        function test_gone_when_everything_fits() {
            flick.contentHeight = 150;
            compare(bar.visible, false);
            compare(bar.room, 0);
        }

        function test_follows_the_scroll_and_the_width() {
            Theme.apply({ scrollbar: { size: 11, auto_hide: false } });
            compare(bar.width, 11);
            compare(bar.y, 0);
            flick.contentY = 800;
            compare(bar.y, 200 - bar.height);
        }

        function test_hides_only_when_asked() {
            Theme.apply({ scrollbar: { size: 4, auto_hide: true } });
            tryCompare(bar, "opacity", 0);
            flick.contentY = 50;
            tryCompare(bar, "opacity", 1);
            tryCompare(bar, "opacity", 0, 3000);
        }

        function test_drags() {
            mousePress(bar, 2, 5);
            mouseMove(flick, 198, 85);
            mouseMove(flick, 198, 105);
            compare(Math.round(flick.contentY), 500);
            mouseRelease(flick, 198, 105);
        }
    }
}
