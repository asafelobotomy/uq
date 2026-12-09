// A keyboard layout's main block drawn as key caps: what each key types, with the Shift
// character small above it. `keysJson` is InputModel.layoutKeys' answer ({rows} or {error}).
// Read-only: it shows a layout before or after it is added, and changes nothing.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: preview

    property string keysJson: "{}"
    /// The layout's name, shown above the keys.
    property string title: ""
    readonly property var keys: {
        try {
            return JSON.parse(keysJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var rows: keys.rows || []
    readonly property real unit: Kirigami.Units.gridUnit * 2.2

    objectName: "keyboardPreview"
    spacing: Kirigami.Units.smallSpacing
    Accessible.role: Accessible.Grouping
    Accessible.name: "Keys of " + preview.title

    UqLabel {
        text: preview.title
        font.bold: true
        visible: preview.title !== ""
    }
    UqLabel {
        objectName: "previewError"
        visible: !!preview.keys.error
        text: String(preview.keys.error || "")
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
    }
    Repeater {
        model: preview.rows
        delegate: Row {
            id: keyRow
            required property var modelData
            required property int index
            spacing: Kirigami.Units.smallSpacing / 2
            // Each row starts a little further right, as on a real keyboard.
            leftPadding: [0, 0.6, 0.85, 0.35][keyRow.index] * preview.unit

            Repeater {
                model: keyRow.modelData
                delegate: Rectangle {
                    id: keyCap
                    required property var modelData
                    readonly property bool twoChars: modelData.shift !== "" && modelData.shift !== String(modelData.base).toUpperCase()
                    width: preview.unit
                    height: preview.unit
                    radius: Kirigami.Units.cornerRadius
                    color: Kirigami.Theme.alternateBackgroundColor
                    border.width: 1
                    border.color: Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, 0.25)
                    Accessible.role: Accessible.StaticText
                    Accessible.name: String(modelData.base) + (keyCap.twoChars ? ", Shift " + modelData.shift : "")

                    UqLabel {
                        visible: keyCap.twoChars
                        anchors.left: parent.left
                        anchors.top: parent.top
                        anchors.leftMargin: Kirigami.Units.smallSpacing
                        anchors.topMargin: 1
                        text: String(keyCap.modelData.shift)
                        font.pointSize: Kirigami.Theme.smallFont.pointSize
                        opacity: 0.7
                    }
                    UqLabel {
                        anchors.centerIn: keyCap.twoChars ? undefined : parent
                        anchors.left: keyCap.twoChars ? parent.left : undefined
                        anchors.bottom: keyCap.twoChars ? parent.bottom : undefined
                        anchors.leftMargin: Kirigami.Units.smallSpacing
                        anchors.bottomMargin: 1
                        text: keyCap.twoChars ? String(keyCap.modelData.base) : String(keyCap.modelData.shift || keyCap.modelData.base)
                    }
                }
            }
        }
    }
}
