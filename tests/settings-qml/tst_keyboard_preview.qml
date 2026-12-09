import QtQuick
import QtTest
import "../../apps/uq-settings/qml/components"

Item {
    id: root
    width: 700
    height: 300

    Component {
        id: comp
        KeyboardPreview {
            width: 700
            title: "German"
            keysJson: JSON.stringify({ rows: [[{ base: "1", shift: "!" }, { base: "´", shift: "`" }], [{ base: "q", shift: "Q" }, { base: "z", shift: "Z" }]] })
        }
    }

    TestCase {
        name: "KeyboardPreview"
        when: windowShown

        function test_rows_and_error() {
            const p = createTemporaryObject(comp, root);
            compare(p.rows.length, 2);
            verify(!findChild(p, "previewError").visible);
            p.keysJson = JSON.stringify({ error: "This layout can't be shown." });
            compare(p.rows.length, 0);
            verify(findChild(p, "previewError").visible);
            p.keysJson = "not json";
            compare(p.rows.length, 0);
        }
    }
}
