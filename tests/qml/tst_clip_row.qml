import QtQuick
import QtTest
import "../../shell/clip/parts"

// A row of the clipboard history under a mouse: a click pastes it, and the buttons on the
// highlighted row do their own thing only.
TestCase {
    id: tc
    name: "clip_row"
    visible: true
    when: windowShown
    width: 520
    height: 80

    property var calls: []

    ClipRow {
        id: row
        width: tc.width
        height: implicitHeight
        index: 0
        heading: "Pinned"
        selected: true
        entry: ({ id: 7, kind: "text", bytes: 5, created: 0, pinned: true, preview: "hello", path: "" })
        onActivated: tc.calls.push("paste")
        onCopyAsked: tc.calls.push("copy")
        onPinAsked: tc.calls.push("pin")
        onForgetAsked: tc.calls.push("forget")
    }

    function init() { calls = []; row.selected = true; }

    function find(item, label) {
        if (item.text === label && item.activated)
            return item;
        for (var i = 0; i < item.children.length; i++) {
            var f = find(item.children[i], label);
            if (f)
                return f;
        }
        return null;
    }

    function test_buttons_do_not_paste() {
        ["Copy", "Unpin", "Forget"].forEach(function (label) {
            var b = tc.find(row, label);
            verify(b !== null && b.visible, label);
            mouseClick(b);
        });
        compare(calls, ["copy", "pin", "forget"]);
    }

    function test_a_click_on_the_text_pastes() {
        mouseClick(row, 60, row.height - 10);
        compare(calls, ["paste"]);
    }

    function test_the_heading_is_not_the_row() {
        mouseClick(row, 60, 5);
        compare(calls, []);
    }

    function test_buttons_only_on_the_highlighted_row() {
        row.selected = false;
        verify(!tc.find(row, "Copy").visible);
    }
}
