// Tests for the uq-qml controls: they build on Theme (a UqThemeBase) and UqPick alone, mark a
// choice as uQ does, and find the app's icons beside qml/.
import QtQuick
import QtQuick.Controls
import QtTest

Item {
    id: root
    width: 400
    height: 300

    Menu {
        id: menu
        UqMenuItem { id: plain; text: "Open" ; keys: "Ctrl+O" }
        UqMenuItem { id: picked; text: "List"; current: true }
        UqMenuItem { id: ticked; text: "Wrap"; checkable: true; checked: true }
        UqMenuItem { id: off; text: "Nothing"; enabled: false }
    }
    UqCombo { id: combo; model: ["One", "Two", "Three"]; currentIndex: 1 }
    IconButton { id: icon; y: 50; iconName: "dot"; tip: "A dot" }
    PillButton { id: pill; y: 100; text: "Save"; primary: true }
    PillButton { id: danger; y: 140; text: "Delete"; primary: true; danger: true }
    PillButton { id: quiet; y: 180; text: "Cancel" }
    // A window's own shortcut on the keys that press a button, as a player's Space is.
    Shortcut { sequences: ["Space", "Return"]; onActivated: root.stolen += 1 }
    property int stolen: 0
    SignalSpy { id: iconClicks; target: icon; signalName: "clicked" }
    SignalSpy { id: pillClicks; target: pill; signalName: "clicked" }
    ThemedSwitch { id: sw; y: 220; text: "On" }
    // In an app the toast sits on the window's overlay; a test view has none (Qt 6.12).
    Toast { id: toast; parent: root }

    TestCase {
        name: "UqQml"
        when: windowShown

        function test_menu_marks_the_choice() {
            menu.open();
            verify(!plain.current);
            verify(picked.current);
            verify(ticked.current, "a checked entry is the one in effect");
            compare(picked.background.selected, true);
            compare(off.background.usable, false);
            menu.close();
        }

        function test_keys_show_on_the_right() {
            menu.open();
            const more = plain.contentItem.children[1];
            verify(more.visible);
            compare(more.text, "Ctrl+O");
            verify(!picked.contentItem.children[1].visible);
            menu.close();
        }

        function test_combo_rows_are_menu_items() {
            combo.popup.open();
            tryVerify(function () { return combo.popup.opened; });
            const view = combo.popup.contentItem;
            tryVerify(function () { return view.itemAtIndex(1) !== null; });
            verify(view.itemAtIndex(1).current);
            verify(!view.itemAtIndex(0).current);
            combo.popup.close();
        }

        function test_icons_come_from_icons_beside_qml() {
            verify(String(icon.icon.source).endsWith("/icons/dot.svg"), icon.icon.source);
            compare(icon.width, 40);
        }

        function test_tab_reaches_a_button_and_keys_press_it() {
            icon.forceActiveFocus(Qt.TabFocusReason);
            verify(icon.activeFocus);
            verify(findChild(icon, "focusRing").visible, "the keyboard's place shows");
            iconClicks.clear();
            root.stolen = 0;
            keyClick(Qt.Key_Space);
            keyClick(Qt.Key_Return);
            compare(iconClicks.count, 2);
            keyClick(Qt.Key_Tab);
            verify(pill.activeFocus, "Tab goes from button to button");
            verify(!findChild(icon, "focusRing").visible);
            pillClicks.clear();
            keyClick(Qt.Key_Space);
            keyClick(Qt.Key_Enter);
            compare(pillClicks.count, 2);
            compare(root.stolen, 0, "the window's shortcuts wait while a button has the keyboard");
        }

        function test_a_click_leaves_the_keyboard_where_it_was() {
            pill.forceActiveFocus(Qt.TabFocusReason);
            mouseClick(icon);
            verify(pill.activeFocus);
            verify(!icon.activeFocus);
        }

        function test_pills() {
            compare(pill.background.color, Theme.accent);
            compare(danger.background.color, Theme.error);
            compare(quiet.background.color, Theme.surfaceAlt);
            compare(pill.fg, Theme.accentText);
        }

        function test_switch_turns_accent() {
            verify(!sw.checked);
            mouseClick(sw);
            verify(sw.checked);
            tryCompare(sw.indicator, "color", Theme.accent);
        }

        function test_toast_failure_has_copy() {
            toast.show("Saved");
            verify(!toast.failure);
            toast.show("Couldn't save: disk full");
            verify(toast.failure);
            compare(toast.text, "Couldn't save: disk full");
            tryVerify(function () { return toast.visible; });
        }

        // A name from outside must never be read as markup: Qt would fetch an <img> in it.
        function plainBelow(item, seen) {
            if (item.textFormat !== undefined && item.text !== undefined) {
                compare(item.textFormat, Text.PlainText, "plain text: " + item);
                seen.n++;
            }
            const kids = item.children || [];
            for (let i = 0; i < kids.length; i++)
                plainBelow(kids[i], seen);
            if (item.contentItem && item.contentItem !== item)
                plainBelow(item.contentItem, seen);
        }
        function test_every_label_is_plain_text() {
            toast.show("<img src='http://127.0.0.1:9/x.png'>name");
            const seen = { n: 0 };
            plainBelow(root, seen);
            verify(seen.n >= 3, "labels found: " + seen.n);
        }
    }
}
