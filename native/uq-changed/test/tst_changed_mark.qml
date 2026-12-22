// qmltestrunner -input native/uq-changed/test
import QtQuick
import QtQuick.Layouts
import QtTest
import ".."

TestCase {
    id: tc
    name: "UqChangedMark"
    width: 400
    height: 100
    visible: true
    when: windowShown

    Component {
        id: comp
        RowLayout {
            property alias mark: m
            width: 300
            height: 40
            Text { text: "Wrap"; Layout.fillWidth: true }
            UqChangedMark { id: m; defaultText: "On" }
        }
    }
    SignalSpy { id: spy; signalName: "putBack" }

    function test_takes_no_room_until_changed_and_on() {
        const row = createTemporaryObject(comp, tc);
        verify(!row.mark.visible);
        row.mark.changed = true;
        verify(row.mark.visible);
        row.mark.on = false;
        verify(!row.mark.visible);
    }

    function test_tint_fills_the_row() {
        const row = createTemporaryObject(comp, tc);
        row.mark.changed = true;
        const tint = findChild(row, "changedTint");
        tryCompare(tint, "height", 40);
        tryVerify(() => tint.mapToItem(row, 0, 0).x === -8 && tint.mapToItem(row, 0, 0).y === 0);
        compare(tint.width, 316);
    }

    function test_click_and_keyboard_put_it_back() {
        const row = createTemporaryObject(comp, tc);
        row.mark.changed = true;
        spy.target = row.mark;
        spy.clear();
        waitForRendering(row);
        mouseClick(row.mark);
        compare(spy.count, 1);
        row.mark.forceActiveFocus(Qt.TabFocusReason);
        keyClick(Qt.Key_Space);
        compare(spy.count, 2);
        compare(row.mark.tip, "Changed from the default (On)");
        row.mark.canPutBack = false;
        mouseClick(row.mark);
        compare(spy.count, 2);
    }
}
