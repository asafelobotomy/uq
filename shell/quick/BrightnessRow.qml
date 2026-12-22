import QtQuick
import QtQuick.Layouts
import "../core"

// One brightness slider: the screen's name when there is more than one, the slider and its level.
ColumnLayout {
    id: root

    property string label: ""
    property int percent: 0
    signal moved(real fraction)
    signal stepped(int dir)

    Layout.fillWidth: true
    spacing: 0

    UqText {
        Layout.fillWidth: true
        Layout.leftMargin: 28 + Theme.gapIn * 2
        visible: root.label !== ""
        text: root.label
        elide: Text.ElideRight
        color: Theme.textMuted
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Theme.gapIn * 2

        UqText {
            Layout.preferredWidth: 28
            horizontalAlignment: Text.AlignHCenter
            text: "☀"
            font.pixelSize: Theme.fontSize + 2
            Accessible.ignored: true
        }
        QsSlider {
            Layout.fillWidth: true
            value: root.percent / 100
            Accessible.name: root.label === "" ? "Brightness" : "Brightness of " + root.label
            onMoved: function (v) { root.moved(v); }
            onStepped: function (dir) { root.stepped(dir); }
        }
        UqText {
            Layout.preferredWidth: 34
            horizontalAlignment: Text.AlignRight
            text: root.percent + "%"
            color: Theme.textMuted
        }
    }
}
