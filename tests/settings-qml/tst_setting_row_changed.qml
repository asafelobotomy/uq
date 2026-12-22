// A setting that isn't at its default: SettingRow finds the map around it, marks itself, counts on
// its tab and hands the put-back to whoever holds the map.
import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

TestCase {
    id: tc
    name: "SettingRowChanged"
    visible: true
    when: windowShown
    width: 900
    height: 400

    Component {
        id: comp
        Item {
            id: win
            width: 900
            height: 400
            property bool markChanges: true
            property var changedSettings: ({})
            property var asked: []
            function resetSetting(id) { win.asked = win.asked.concat([id]); }
            property alias row: first
            property alias other: second
            property alias appRow: third
            property alias app: appPage
            property alias tab: tab
            SettingsTab {
                id: tab
                width: 900
                height: 200
                SettingRow { id: first; settingId: "gaps"; label: "Gaps" }
                SettingRow { id: second; settingId: "blur"; label: "Blur" }
            }
            // An app's page inside the window: its own map, never uQ's.
            Item {
                id: appPage
                y: 200
                width: 900
                height: 200
                property var changedSettings: ({})
                SettingRow { id: third; width: 900; settingId: "gaps"; label: "Gaps of the app's own" }
            }
        }
    }

    function test_marks_only_the_changed_row_and_counts_it() {
        const win = createTemporaryObject(comp, tc);
        verify(!win.row.marked);
        compare(win.tab.markedRows, 0);
        win.changedSettings = { gaps: "5 px" };
        verify(win.row.marked);
        verify(!win.other.marked);
        verify(!win.appRow.marked, "an app's row took uQ's mark");
        compare(win.tab.markedRows, 1);
        verify(findChild(win.row, "changedBar").visible);
        compare(win.row.Accessible.description, "Changed from the default (5 px)");
        win.changedSettings = {};
        verify(!win.row.marked);
        compare(win.tab.markedRows, 0);
    }

    function test_switched_off_marks_nothing() {
        const win = createTemporaryObject(comp, tc);
        win.changedSettings = { gaps: "" };
        win.markChanges = false;
        verify(!win.row.marked);
        verify(!findChild(win.row, "putBack").visible);
        compare(win.tab.markedRows, 0);
    }

    function test_put_back() {
        const win = createTemporaryObject(comp, tc);
        win.changedSettings = { gaps: "5 px" };
        const button = findChild(win.row, "putBack");
        tryVerify(() => button.visible && button.width > 0);
        waitForRendering(win);
        mouseClick(button);
        compare(win.asked, ["gaps"]);
    }

    function test_an_app_page_marks_its_own() {
        const win = createTemporaryObject(comp, tc);
        win.app.changedSettings = { gaps: "Off" };
        verify(win.appRow.marked);
        verify(!win.row.marked);
        // The page has no resetSetting: the mark shows, the button can't be pressed.
        verify(!findChild(win.appRow, "putBack").enabled);
    }

    Component {
        id: wrapped
        Item {
            property bool markChanges: true
            property var changedSettings: ({ limit: "None" })
            property string asked
            function resetSetting(id) { asked = id; }
            Item {
                property string changedKey: "limit"
                SettingRow { objectName: "named"; settingId: "card"; label: "Limit" }
            }
        }
    }

    function test_a_wrapper_names_the_row() {
        const page = createTemporaryObject(wrapped, tc);
        const row = findChild(page, "named");
        verify(row.marked);
        compare(row.defaultText, "None");
        findChild(row, "putBack").clicked();
        compare(page.asked, "limit");
    }

    function test_no_page_around_it() {
        const row = createTemporaryObject(Qt.createComponent("../../apps/uq-settings/qml/components/SettingRow.qml"), tc,
                                          { settingId: "gaps", label: "Gaps" });
        verify(!row.marked);
    }
}
