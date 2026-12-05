// Tests for UqCopy and UqCopyAction: "Copy to clipboard" for an error, a code or an id.
import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

Item {
    width: 300
    height: 200

    UqCopy { id: button; copyText: "Couldn't save\nCode: UQ-123"; tickFor: 300 }
    UqCopy { id: empty }
    UqCopyAction { id: action; copyText: "[BND-004] The AUR didn't answer" }
    UqErrorLine { id: line; y: 100; width: 280; text: "Couldn't add the repo: <b>403</b>" }
    UqErrorLine { id: calm; y: 130; width: 280; text: "Added."; color: Theme.text; copyText: "" }
    TextEdit { id: paste; y: 170 }

    function clipboard() {
        paste.text = "";
        paste.paste();
        return paste.text;
    }

    TestCase {
        name: "UqCopy"
        when: windowShown

        function test_a_click_copies_all_of_it() {
            verify(button.visible);
            compare(button.text, "Copy to clipboard");
            mouseClick(button);
            compare(clipboard(), "Couldn't save\nCode: UQ-123");
            verify(button.copied);
            compare(button.text, "Copied");
            tryVerify(function () { return !button.copied; }, 2000);
            compare(button.text, "Copy to clipboard");
        }

        function test_the_keyboard_copies_too() {
            button.copyText = "id 42";
            button.forceActiveFocus();
            keyClick(Qt.Key_Space);
            compare(clipboard(), "id 42");
            button.copyText = "Couldn't save\nCode: UQ-123";
        }

        function test_nothing_to_copy_hides_it() {
            verify(!empty.visible);
            verify(!empty.copyNow());
        }

        function test_hover_takes_the_pick_look() {
            mouseMove(button, 2, 2);
            mouseMove(button, 6, 6);
            tryVerify(function () { return button.hovered; });
            verify(button.background.underCursor);
            verify(button.background.border.width > 0);
        }

        function test_an_error_line_copies_its_plain_text() {
            verify(Qt.colorEqual(line.color, Theme.error));
            compare(line.label.textFormat, Text.PlainText);
            const b = findChild(line, "errorCopy");
            mouseClick(b);
            compare(clipboard(), "Couldn't add the repo: <b>403</b>");
            verify(!findChild(calm, "errorCopy").visible);
        }

        function test_the_action_copies() {
            compare(action.icon.name, "edit-copy");
            action.trigger();
            compare(clipboard(), "[BND-004] The AUR didn't answer");
            compare(action.icon.name, "checkmark");
            compare(action.text, "Copied");
            verify(action.displayHint & Kirigami.DisplayHint.IconOnly);
        }
    }
}
