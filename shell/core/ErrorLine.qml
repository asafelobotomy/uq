import QtQuick
import QtQuick.Layouts

// One line saying what failed, in the error colour, with a "Copy to clipboard" button beside it
// that copies the whole line (UqCopy). Takes a UqText's place:
//
//     ErrorLine { visible: BarLayout.error !== ""; text: BarLayout.error }
RowLayout {
    id: line

    property alias text: label.text
    property alias color: label.color
    property alias wrapMode: label.wrapMode
    property alias maximumLineCount: label.maximumLineCount
    property alias elide: label.elide
    // What the copy button copies: the line itself unless set; "" hides the button.
    property string copyText: label.text

    spacing: Theme.gapIn

    UqText {
        id: label
        color: Theme.error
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
