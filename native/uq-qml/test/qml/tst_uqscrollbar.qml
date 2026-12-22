// Tests for uQ's scroll bar: thin and always there while there is more than fits, and wider or
// hiding when uQ's Settings say so.
import QtQuick
import QtQuick.Controls
import QtTest

Item {
    id: root
    width: 400
    height: 300

    Flickable {
        id: flick
        width: 200
        height: 200
        contentWidth: width
        contentHeight: 1000
        ScrollBar.vertical: UqScrollBar { id: bar }
    }
    UqScrollView {
        id: view
        x: 200
        width: 200
        height: 200
        contentWidth: availableWidth
        Rectangle {
            id: page
            implicitHeight: 1000
            width: view.availableWidth
        }
    }

    TestCase {
        name: "UqScrollBar"
        when: windowShown

        function settings(size, autoHide) {
            Theme.tokens = { present: true, colors: {}, motion: { reduce: true }, scrollbar: { size: size, autoHide: autoHide } };
        }
        function cleanup() {
            Theme.tokens = { present: false };
            flick.contentHeight = 1000;
            page.implicitHeight = 1000;
            flick.contentY = 0;
            view.contentItem.contentY = 0;
        }

        function test_thin_and_there_without_scrolling() {
            compare(bar.width, 8);
            compare(flick.ScrollBar.vertical.room, 8);
            compare(bar.contentItem.width, 4);
            verify(bar.visible);
            compare(bar.active, false);
            compare(bar.contentItem.opacity, 1);
            wait(1200); // the stock bar has gone by now
            compare(bar.contentItem.opacity, 1);
        }

        function test_no_bar_when_everything_fits() {
            flick.contentHeight = 100;
            tryCompare(bar, "visible", false);
            compare(bar.room, 0);
        }

        function test_width_follows_uq() {
            settings(11, false);
            tryCompare(bar, "width", 15);
            compare(bar.contentItem.width, 11);
            tryCompare(view, "rightPadding", 15);
        }

        function test_hides_only_when_asked() {
            settings(4, true);
            tryCompare(bar.contentItem, "opacity", 0);
            flick.contentY = 100;
            tryCompare(bar.contentItem, "opacity", 1);
            tryCompare(bar.contentItem, "opacity", 0, 3000);
        }

        function test_dragging_scrolls() {
            const down = view.ScrollBar.vertical;
            mousePress(down, 4, 10);
            mouseMove(down, 4, 60);
            mouseMove(down, 4, 90);
            verify(view.contentItem.contentY > 200, "" + view.contentItem.contentY);
            mouseRelease(down, 4, 90);
        }

        function test_the_view_keeps_room_beside_the_content() {
            compare(page.width, 192);
            page.implicitHeight = 100;
            tryCompare(page, "width", 200);
        }

        function test_a_long_list_keeps_a_handle_to_grab() {
            flick.contentHeight = 200000;
            tryVerify(() => bar.contentItem.height >= 24, 1000, "height " + bar.contentItem.height);
        }
    }
}
