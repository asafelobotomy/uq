// A card for something that failed: a title and the error text, both plain text, and a
// "Copy to clipboard" button that copies both (an app's Settings page gets it with no change).
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Rectangle {
    id: card

    property string title
    property string detail
    /// What the copy button puts on the clipboard: the title, then the error text.
    readonly property string copyText: [card.title, card.detail].filter(s => s && s !== "").join("\n")

    implicitWidth: Kirigami.Units.gridUnit * 24
    implicitHeight: row.implicitHeight + Kirigami.Units.largeSpacing * 2
    radius: Kirigami.Units.cornerRadius
    color: Qt.rgba(Kirigami.Theme.negativeTextColor.r, Kirigami.Theme.negativeTextColor.g,
                   Kirigami.Theme.negativeTextColor.b, 0.12)
    border.width: 1
    border.color: Kirigami.Theme.negativeTextColor

    Accessible.role: Accessible.AlertMessage
    Accessible.name: title
    Accessible.description: detail

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.smallSpacing

        ColumnLayout {
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop

            UqLabel {
                objectName: "errorTitle"
                text: card.title
                font.bold: true
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            UqLabel {
                objectName: "errorDetail"
                text: card.detail
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
        UqCopy {
            objectName: "errorCopy"
            copyText: card.copyText
            Layout.alignment: Qt.AlignTop
        }
    }
}
