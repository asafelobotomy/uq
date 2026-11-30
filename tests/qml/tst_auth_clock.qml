import QtQuick
import QtTest
import "../../shell/auth"

// The lock and login screens' clock follows the desktop's 12 or 24-hour choice.
Item {
    width: 600
    height: 300

    Clock {
        id: clock
        date: new Date(2026, 10, 30, 15, 7)
    }

    TestCase {
        name: "auth_clock"
        when: windowShown

        function time() {
            for (var i = 0; i < clock.children.length; i++)
                if (clock.children[i].objectName === "clockTime")
                    return clock.children[i].text;
            return null;
        }

        function test_24_hours_unless_told() {
            clock.h24 = true;
            compare(time(), "15:07");
            clock.h24 = false;
            compare(time(), "3:07 PM");
        }
    }
}
