// The shell's ErrorLine: an error in the error colour with a "Copy to clipboard" button.
import QtQuick
import QtTest
import "../../shell/core"

Item {
    width: 400
    height: 200

    ErrorLine { id: line; width: 380; text: "Couldn't start kyko: no such file" }
    ErrorLine { id: night; y: 60; width: 380; text: "From 20:00 to 07:00"; copyText: "" }
    TextEdit { id: paste; y: 150 }

    TestCase {
        name: "ErrorLine"
        when: windowShown

        function test_the_copy_button_copies_the_line() {
            const b = findChild(line, "errorCopy");
            verify(b.visible);
            mouseClick(b);
            paste.text = "";
            paste.paste();
            compare(paste.text, "Couldn't start kyko: no such file");
            verify(Qt.colorEqual(line.color, Theme.error));
        }

        function test_no_copy_when_there_is_no_error() {
            verify(!findChild(night, "errorCopy").visible);
        }
    }
}
