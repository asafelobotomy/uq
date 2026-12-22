// A search result on a page that is still being made: the row asks for its tab before the page
// has connected its tabs, and the tab keeps that until the page asks (SettingsPage.restore).
import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

Item {
    id: root
    width: 900
    height: 600

    Component {
        id: comp
        SettingsTab {
            width: 900
            height: 600
            title: "Second"
            SettingRow {
                settingId: "wanted-row"
                highlight: "wanted-row"
                label: "A row"
            }
        }
    }

    TestCase {
        name: "SearchTab"
        when: windowShown

        function test_a_tab_keeps_what_was_asked_before_the_page_was_ready() {
            const t = createTemporaryObject(comp, root);
            verify(t.wanted);
        }
        function test_a_ready_page_is_asked_at_once() {
            const t = createTemporaryObject(comp, root);
            t.wanted = false;
            let shown = null;
            t.activateHook = x => shown = x;
            t.activate();
            compare(shown, t);
            verify(!t.wanted);
        }
    }
}
