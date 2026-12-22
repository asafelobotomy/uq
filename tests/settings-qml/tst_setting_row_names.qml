// A row names its controls for a screen reader when they have no name of their own.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import QtTest
import "../../apps/uq-settings/qml/components"

Item {
    id: root
    width: 900
    height: 200

    Component {
        id: comp
        SettingRow {
            width: 900
            label: "Size"
            QQC2.ComboBox { objectName: "box"; model: ["Small", "Large"] }
            QQC2.SpinBox { objectName: "spin" }
            QQC2.Switch { objectName: "toggle" }
            QQC2.Button { objectName: "button"; text: "Reset" }
            QQC2.TextField { objectName: "named"; Accessible.name: "Custom size" }
            RowLayout {
                QQC2.TextField { objectName: "field"; placeholderText: "10 px" }
                QQC2.Slider { objectName: "slider" }
            }
        }
    }

    TestCase {
        name: "SettingRowNames"
        when: windowShown

        function test_controls_take_the_label() {
            const row = createTemporaryObject(comp, root);
            for (const n of ["box", "spin", "toggle", "field", "slider"])
                compare(findChild(row, n).Accessible.name, "Size", n);
            compare(findChild(row, "spin").contentItem.Accessible.name, "Size");
            row.label = "Width";
            compare(findChild(row, "box").Accessible.name, "Width");
        }
        function test_a_name_or_text_of_its_own_is_kept() {
            const row = createTemporaryObject(comp, root);
            compare(findChild(row, "named").Accessible.name, "Custom size");
            verify(findChild(row, "button").Accessible.name !== "Size");
        }
    }
}
