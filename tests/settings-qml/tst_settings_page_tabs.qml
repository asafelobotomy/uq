// The tabs of a page whose own `show()` hides SettingsPage's (kyko's page had one): its tabs
// still open. A page told its id keeps its own tab however early it is made.
import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

Item {
    id: root
    width: 900
    height: 600

    Component {
        id: comp
        SettingsPage {
            anchors.fill: parent
            pageId: "tabs-test"
            title: "Test"
            property int ownShows: 0
            function show(result) {
                ownShows++;
            }
            SettingsTab {
                title: "First"
            }
            SettingsTab {
                title: "Second"
            }
        }
    }

    TestCase {
        name: "SettingsPageTabs"
        when: windowShown

        function test_a_page_with_its_own_show_still_changes_tabs() {
            const p = createTemporaryObject(comp, root);
            const second = findChild(p, "tab-Second");
            verify(second);
            mouseClick(second);
            compare(p.currentIndex, 1);
            mouseClick(findChild(p, "tab-First"));
            compare(p.currentIndex, 0);
            keyClick(Qt.Key_Tab, Qt.ControlModifier);
            compare(p.currentIndex, 1);
            compare(p.ownShows, 0);
        }
        function test_only_the_buttons_are_page_tabs() {
            const p = createTemporaryObject(comp, root);
            compare(findChild(p, "tab-First").Accessible.role, Accessible.PageTab);
            compare(p.tabList[0].Accessible.role, Accessible.Pane);
        }
    }
}
