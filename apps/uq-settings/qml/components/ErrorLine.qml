// One line saying what failed, in the negative colour and as plain text, with a "Copy to
// clipboard" button beside it that copies the whole line. Takes a UqLabel's place:
//
//     ErrorLine { objectName: "saveError"; visible: editor.saveError !== ""; text: editor.saveError }
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

RowLayout {
    id: line

    property alias text: label.text
    property alias wrapMode: label.wrapMode
    property alias color: label.color
    property alias textFormat: label.textFormat
    /// What the copy button copies; the line itself unless set.
    property string copyText: label.text

    spacing: Kirigami.Units.smallSpacing

    Accessible.role: Accessible.AlertMessage
    Accessible.name: label.text

    UqLabel {
        id: label
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignVCenter
    }
    UqCopy {
        objectName: "errorCopy"
        copyText: line.copyText
        Layout.alignment: Qt.AlignTop
    }
}
