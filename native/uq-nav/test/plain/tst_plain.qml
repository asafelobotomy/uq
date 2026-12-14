// UqTapArea and UqFocusRing in a module with no Theme (a Kirigami app): the system palette.
import QtQuick
import QtTest

Item {
    width: 200
    height: 100
    SystemPalette { id: sys }
    Rectangle { id: before; width: 20; height: 20; activeFocusOnTab: true; focus: true }
    UqTapArea { id: tap; x: 40; width: 60; height: 30; name: "Pick" }
    Rectangle { id: card; y: 50; width: 60; height: 30; activeFocusOnTab: true; UqFocusRing { id: ring } }

    TestCase {
        name: "UqNavPlain"
        when: windowShown

        function test_no_theme_takes_the_palette() {
            card.forceActiveFocus();
            verify(ring.visible);
            verify(!ring.themed);
            compare(ring.border.color, sys.highlight);
            compare(ring.radius, 6);
        }

        function test_tap_area_works_without_a_theme() {
            let n = 0;
            tap.activated.connect(() => n++);
            before.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            verify(tap.keyFocus);
            keyClick(Qt.Key_Space);
            compare(n, 1);
        }
    }
}
