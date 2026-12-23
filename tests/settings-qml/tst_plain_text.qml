import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import "../../apps/uq-settings/qml/components"
import "../../apps/uq-settings/qml/components/plain.js" as Plain

// Names from outside (a Wi-Fi network's, a Bluetooth device's) in tooltips and dialog titles: Qt
// must not take them as HTML, or it fetches the picture an <img> names.
TestCase {
    name: "PlainText"
    width: 200; height: 100
    when: windowShown

    Component { id: auto; Text {} }
    Component { id: tip; HelpTip {} }

    function test_plain() {
        compare(Plain.plain("a < b"), "a <\u2060 b");
        compare(Plain.plain(undefined), "");
        // The markup is drawn as typed, so it is much wider than the letter it would leave.
        const drawn = createTemporaryObject(auto, this, { text: Plain.plain("<b><i>x</i></b>") });
        const letter = createTemporaryObject(auto, this, { text: "x" });
        verify(drawn.implicitWidth > letter.implicitWidth * 5);
    }

    function test_a_help_tip_is_plain() {
        const t = createTemporaryObject(tip, this, { tip: "<img src='http://127.0.0.1:1/x'>" });
        verify(!/<[a-z]/.test(t.QQC2.ToolTip.text));
    }
}
