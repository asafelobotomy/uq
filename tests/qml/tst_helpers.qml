import QtQuick
import QtTest
import "../../shell/quick"
import "../../shell/logic/colors.js" as Colors
import "../../shell/logic/screenshot.js" as S

Item {
    width: 380
    height: 500

    QtObject {
        id: fake
        property bool sharing: false
        property var answer: []
        property int asked: 0
        function call(name, args) {
            asked += 1;
            return { then: function (f) { f(fake.answer); return { catch: function () {} }; } };
        }
    }
    WifiCode { id: code; width: 340; bridge: fake }

    TestCase {
        name: "helpers"
        when: windowShown

        function init() {
            code.wipe();
            fake.sharing = false;
        }
        function test_a_colour_is_written_three_ways() {
            var t = Colors.written("#8AB4F8").map(function (w) { return w.text; });
            compare(t, ["#8ab4f8", "rgb(138, 180, 248)", "hsl(217, 89%, 76%)"]);
            compare(Colors.written("#000000")[2].text, "hsl(0, 0%, 0%)");
            compare(Colors.written("red"), []);
        }
        function test_the_card_takes_a_picked_colour() {
            var f = S.found('{"text":"","codes":[],"missing":"","color":"#8ab4f8","copied":"color"}');
            compare(f.title, "Colour copied");
            compare(f.color, "#8ab4f8");
            compare(S.found('{"codes":[],"color":"javascript:"}').color, "");
        }
        function test_the_code_is_asked_for_only_when_pressed() {
            fake.asked = 0;
            fake.answer = [{ name: "Home", hotspot: false, rows: ["101", "010", "101"] }];
            compare(findChild(code, "code"), null);
            findChild(code, "share").activated();
            compare(fake.asked, 1);
            verify(findChild(code, "code") !== null);
            code.wipe();
            compare(code.codes, null);
        }
        function test_no_code_while_the_screen_is_shared() {
            fake.sharing = true;
            fake.answer = [{ name: "Home", hotspot: false, rows: ["1"] }];
            findChild(code, "share").activated();
            compare(findChild(code, "code"), null);
            verify(findChild(code, "note").text.indexOf("shared") > 0);
        }
    }
}
