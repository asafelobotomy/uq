// Tests for UqTapArea and UqFocusRing: every click has a keyboard path, and the keyboard's
// place shows.
import QtQuick
import QtTest

Item {
    id: root
    width: 300
    height: 200

    property int opened: 0
    property int menus: 0

    Rectangle { id: before; width: 20; height: 20; activeFocusOnTab: true; focus: true }
    UqTapArea {
        id: tap
        x: 40; width: 80; height: 40
        name: "Open Downloads"
        menu: true
        onActivated: root.opened++
        onMenuRequested: root.menus++
    }
    UqTapArea { id: plain; x: 140; width: 40; height: 40; onActivated: root.opened++ }
    UqTapArea { id: mouseOnly; x: 200; width: 40; height: 40; keys: false }
    UqTapArea { id: grabby; x: 250; width: 40; height: 40; focusOnPress: true }
    Rectangle { id: card; y: 100; width: 60; height: 40; activeFocusOnTab: true; UqFocusRing { id: cardRing } }

    function ringOf(area) {
        for (let i = 0; i < area.children.length; i++)
            if (area.children[i].border !== undefined)
                return area.children[i];
        return null;
    }

    TestCase {
        name: "UqTapArea"
        when: windowShown

        function init() {
            root.opened = 0;
            root.menus = 0;
            before.forceActiveFocus();
        }

        function test_tab_reaches_it_and_the_ring_shows() {
            keyClick(Qt.Key_Tab);
            verify(tap.activeFocus);
            verify(tap.keyFocus);
            verify(ringOf(tap).visible);
            keyClick(Qt.Key_Tab);
            verify(plain.activeFocus);
            verify(!ringOf(tap).visible);
        }

        function test_return_enter_and_space_click_it() {
            keyClick(Qt.Key_Tab);
            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Enter, Qt.KeypadModifier);
            keyClick(Qt.Key_Space);
            compare(root.opened, 3);
            keyClick(Qt.Key_Return, Qt.ControlModifier);
            compare(root.opened, 3);
        }

        function test_menu_key_and_shift_f10_right_click_it() {
            keyClick(Qt.Key_Tab);
            keyClick(Qt.Key_Menu);
            keyClick(Qt.Key_F10, Qt.ShiftModifier);
            compare(root.menus, 2);
            mouseClick(tap, 10, 10, Qt.RightButton);
            compare(root.menus, 3);
            compare(root.opened, 0);
        }

        function test_no_menu_leaves_the_menu_key_alone() {
            plain.forceActiveFocus();
            keyClick(Qt.Key_Menu);
            mouseClick(plain, 10, 10, Qt.RightButton);
            compare(root.menus, 0);
            compare(root.opened, 0);
        }

        function test_a_click_still_clicks() {
            mouseClick(tap, 10, 10);
            compare(root.opened, 1);
            verify(!tap.activeFocus);
        }

        function test_a_click_with_focus_on_press_hides_the_ring() {
            mouseClick(grabby, 10, 10);
            verify(grabby.activeFocus);
            verify(!grabby.keyFocus);
            verify(!ringOf(grabby).visible);
            keyClick(Qt.Key_Space);
            verify(grabby.keyFocus);
            verify(ringOf(grabby).visible);
        }

        function test_keys_off_is_skipped_by_tab() {
            plain.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            verify(!mouseOnly.activeFocus);
            verify(grabby.activeFocus);
        }

        function test_screen_readers_see_a_named_button() {
            compare(tap.Accessible.role, Accessible.Button);
            compare(tap.Accessible.name, "Open Downloads");
        }

        function test_a_ring_follows_any_item() {
            verify(!cardRing.visible);
            card.forceActiveFocus();
            verify(cardRing.visible);
            compare(cardRing.width, card.width + 4);
        }
    }
}
