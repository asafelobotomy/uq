import QtQuick
import QtTest
import "../../shell/logic/mark.js" as Mark

TestCase {
    name: "mark"

    // The whole mark (bowl, stroke and the tail reaching 1.3 r towards the bottom right) stays
    // inside the square it is fitted to, at bar sizes and large ones.
    function test_fitStaysInside_data() {
        return [{ tag: "bar", size: 19 }, { tag: "small", size: 12 }, { tag: "big", size: 200 }];
    }
    function test_fitStaysInside(data) {
        var f = Mark.fit(data.size);
        var half = f.lw / 2;
        verify(f.cx - f.r - half >= 0, "left edge");
        verify(f.cy - f.r - half >= 0, "top edge");
        var tail = f.r * 1.3 * Math.SQRT1_2 + half;
        verify(f.cx + Math.max(f.r + half, tail) <= data.size + 0.01, "right edge");
        verify(f.cy + Math.max(f.r + half, tail) <= data.size + 0.01, "bottom edge");
        verify(f.lw >= 1.5, "stroke stays visible");
    }
}
