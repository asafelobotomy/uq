import QtQuick
import QtTest
import "../../shell/logic/clockface.js" as Face

// The clock island's styles: names, figures, hands, dots and words.
TestCase {
    name: "clockface"

    function at(h, m, s) {
        return new Date(2026, 11, 4, h, m, s || 0);
    }

    function test_style_falls_back_to_digital() {
        compare(Face.style(undefined), "digital");
        compare(Face.style({}), "digital");
        compare(Face.style({ style: "sundial" }), "digital");
        compare(Face.style({ style: 3 }), "digital");
        for (var i = 0; i < Face.STYLES.length; i++)
            compare(Face.style({ style: Face.STYLES[i].id }), Face.STYLES[i].id);
        compare(Face.STYLES.length, 6);
        compare(Face.styleName("flip"), "Flip clock");
        compare(Face.styleName("nope"), "Digital");
    }

    function test_ticks_only_when_something_moves_each_second() {
        compare(Face.ticks("digital", false, false), false);
        compare(Face.ticks("digital", true, false), true);
        compare(Face.ticks("blink", false, false), true);
        compare(Face.ticks("blink", false, true), false, "a still colon under reduced motion");
        compare(Face.ticks("flip", false, false), false);
        compare(Face.ticks("analog", true, true), true);
        compare(Face.ticks("words", true, false), false, "words never show seconds");
    }

    function test_parts_and_groups() {
        compare(Face.parts(at(14, 5, 9), true, true), { hour: "14", minute: "05", second: "09", suffix: "" });
        compare(Face.parts(at(14, 5, 9), false, false), { hour: "2", minute: "05", second: "", suffix: "PM" });
        compare(Face.parts(at(0, 0), false, false).hour, "12");
        compare(Face.parts(at(0, 0), false, false).suffix, "AM");
        compare(Face.parts(at(12, 0), false, false), { hour: "12", minute: "00", second: "", suffix: "PM" });
        compare(Face.parts(at(0, 7), true, false).hour, "00");
        compare(Face.groups(at(9, 30, 45), true, true), ["09", "30", "45"]);
        compare(Face.groups(at(9, 30, 45), false, false), ["9", "30"]);
    }

    function test_colon() {
        verify(Face.colonOn(at(1, 1, 2)));
        verify(!Face.colonOn(at(1, 1, 3)));
    }

    function test_hands() {
        compare(Face.hands(at(3, 0), false), { hour: 90, minute: 0, second: 0 });
        compare(Face.hands(at(15, 30, 20), false), { hour: 105, minute: 180, second: 0 });
        compare(Face.hands(at(15, 30, 20), true), { hour: 105, minute: 182, second: 120 });
        compare(Face.hands(at(0, 0), true).hour, 0);
    }

    function test_bits_and_columns() {
        compare(Face.bits("5", 4), [false, true, false, true]);
        compare(Face.bits("2", 2), [true, false]);
        compare(Face.bits("x", 3), [false, false, false]);
        compare(Face.bitCount(1), 1);
        compare(Face.bitCount(2), 2);
        compare(Face.bitCount(5), 3);
        compare(Face.bitCount(9), 4);
        var c = Face.columns(["23", "59"], true);
        compare(c.length, 4);
        compare(c[0], { group: 0, bits: [true, false] });
        compare(c[1], { group: 0, bits: [false, false, true, true] });
        compare(c[2], { group: 1, bits: [true, false, true] });
        compare(c[3], { group: 1, bits: [true, false, false, true] });
        // The 12-hour clock's hour is padded, and its tens need one dot.
        var d = Face.columns(["9", "05", "30"], false);
        compare(d.length, 6);
        compare(d[0], { group: 0, bits: [false] });
        compare(d[1].bits, [true, false, false, true]);
        compare(d[4], { group: 2, bits: [false, true, true] });
    }

    function test_words() {
        compare(Face.words(at(14, 0)), "Two o'clock");
        compare(Face.words(at(14, 2)), "Two o'clock");
        compare(Face.words(at(14, 3)), "Five past two");
        compare(Face.words(at(14, 15)), "Quarter past two");
        compare(Face.words(at(14, 25)), "Twenty-five past two");
        compare(Face.words(at(14, 30)), "Half past two");
        compare(Face.words(at(14, 35)), "Twenty-five to three");
        compare(Face.words(at(14, 45)), "Quarter to three");
        compare(Face.words(at(14, 58)), "Three o'clock");
        compare(Face.words(at(0, 1)), "Midnight");
        compare(Face.words(at(23, 58)), "Midnight");
        compare(Face.words(at(12, 0)), "Noon");
        compare(Face.words(at(11, 40)), "Twenty to twelve");
        compare(Face.words(at(12, 30)), "Half past twelve");
        compare(Face.words(at(0, 20)), "Twenty past twelve");
    }
}
