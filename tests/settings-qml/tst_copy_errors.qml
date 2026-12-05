// Every error in Settings can be copied whole: ErrorCard (an app's page's too), ErrorLine,
// RuleMessage when it says what went wrong, and the Problems page's codes.
import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

Item {
    width: 600
    height: 400

    ErrorCard { id: card; title: "Couldn't read Bindle's state"; detail: "[BND-012] bindle exited 1" }
    ErrorCard { id: quiet; y: 120; title: "Only a title" }
    ErrorLine { id: line; y: 200; width: 400; text: "That wasn't saved: <b>no</b>" }
    RuleMessage { id: notice; y: 240; width: 400; lines: ["Close and reopen kyko to apply."] }
    RuleMessage { id: refusal; y: 300; width: 400; negative: true; lines: ["Hyprland said no", "[RULE-3] bad match"] }
    TextEdit { id: paste; y: 380 }

    function clipboard() {
        paste.text = "";
        paste.paste();
        return paste.text;
    }

    TestCase {
        name: "CopyErrors"
        when: windowShown

        function test_the_error_card_copies_title_and_detail() {
            const b = findChild(card, "errorCopy");
            verify(b.visible);
            mouseClick(b);
            compare(clipboard(), "Couldn't read Bindle's state\n[BND-012] bindle exited 1");
            verify(b.copied);
            compare(findChild(quiet, "errorCopy").copyText, "Only a title");
        }

        function test_an_error_line_copies_its_text_as_written() {
            const b = findChild(line, "errorCopy");
            mouseClick(b);
            compare(clipboard(), "That wasn't saved: <b>no</b>");
            compare(line.textFormat, Text.PlainText);
        }

        function test_only_a_negative_rule_message_offers_a_copy() {
            verify(!findChild(notice, "copy").visible);
            const b = findChild(refusal, "copy");
            verify(b.visible);
            mouseClick(b);
            compare(clipboard(), "Hyprland said no\n[RULE-3] bad match");
        }
    }
}
