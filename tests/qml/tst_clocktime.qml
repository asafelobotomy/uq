import QtQuick
import QtTest
import "../../shell/core"
import "../../shell/bar/islands/clock"

// The clock island's styles as drawn: each one loads and takes room, the colon blinks only
// when motion is allowed, and a flip card turns once and comes to rest on the new figure.
TestCase {
    id: tc
    name: "clocktime"
    when: windowShown
    width: 400
    height: 100

    Component {
        id: timeC
        ClockTime {}
    }
    Component {
        id: digitC
        FlipDigit {}
    }
    Component {
        id: digitalC
        DigitalFace {}
    }

    function cleanup() {
        Settings.values = ({});
    }

    function at(h, m, s) {
        return new Date(2026, 11, 4, h, m, s || 0);
    }

    function test_every_style_draws_data() {
        return [{ tag: "digital" }, { tag: "blink" }, { tag: "flip" }, { tag: "analog" },
                { tag: "words" }, { tag: "binary" }, { tag: "sundial" }];
    }
    function test_every_style_draws(data) {
        var t = createTemporaryObject(timeC, tc, { style: data.tag, date: at(14, 30, 45), seconds: true });
        verify(t !== null);
        verify(t.implicitWidth > 0, "width");
        verify(t.implicitHeight > 0, "height");
    }

    function test_seconds_and_am_pm_take_room() {
        var t = createTemporaryObject(timeC, tc, { style: "flip", date: at(14, 30, 45) });
        var plain = t.implicitWidth;
        t.seconds = true;
        tryVerify(function () { return t.implicitWidth > plain; }, 1000, "seconds add cards");
        var withSeconds = t.implicitWidth;
        t.h24 = false;
        tryVerify(function () { return t.implicitWidth !== withSeconds; }, 1000,
                  "the 12-hour clock has one hour card and AM/PM");
        t.compact = true;
        tryVerify(function () { return t.implicitWidth < plain; }, 1000, "Small: hours and minutes only");
    }

    function test_colon_blinks_unless_motion_is_reduced() {
        var d = createTemporaryObject(digitalC, tc, { date: at(14, 30, 1), blink: true });
        var colon = findChild(d, "clockColon");
        verify(colon !== null);
        compare(d.colonLit, false, "odd second");
        tryVerify(function () { return colon.opacity < 0.5; });
        d.date = at(14, 30, 2);
        compare(d.colonLit, true);
        tryCompare(colon, "opacity", 1);
        d.date = at(14, 30, 3);
        Settings.values = ({ ui: { reduce_motion: true } });
        compare(d.colonLit, true, "still under reduced motion");
        d.blink = false;
        Settings.values = ({});
        compare(d.colonLit, true, "the plain digital clock never blinks");
    }

    function test_flip_card_turns_once() {
        var c = createTemporaryObject(digitC, tc, { value: "4" });
        compare(c.flipping, false, "at rest when made");
        compare(c.from, "4");
        c.value = "5";
        compare(c.flipping, true);
        compare(c.from, "4", "the old figure until the flap lands");
        tryCompare(c, "flipping", false, 2000);
        compare(c.from, "5");
        // A change mid-flip starts again from the figure that was on its way in.
        c.value = "6";
        c.value = "7";
        compare(c.from, "6");
        tryCompare(c, "flipping", false, 2000);
        compare(c.from, "7");
    }

    function test_flip_card_just_changes_under_reduced_motion() {
        Settings.values = ({ ui: { reduce_motion: true } });
        var c = createTemporaryObject(digitC, tc, { value: "4" });
        c.value = "5";
        compare(c.flipping, false);
        compare(c.from, "5");
    }
}
