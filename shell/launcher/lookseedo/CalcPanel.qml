pragma ComponentBehavior: Bound
// The calculator that drops down when what's typed is maths: the sum and its answer, then a
// scientific block and a number pad. A click on a key types it into the search field; a key
// typed on the keyboard lights the same key here.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/calcpad.js" as CP

ColumnLayout {
    id: calc
    // Passed in: the look=see>do_ window, its CalcKeys, the calculator row, and whether the row
    // is the one chosen (Enter copies its answer).
    property var root
    property var keys
    property var item
    property bool selected: false

    readonly property int keyHeight: 30
    readonly property bool pending: item && item.pending === true
    objectName: "lookseedoCalc"
    spacing: Theme.gapIn

    // The sum as typed and its answer.
    Rectangle {
        Layout.fillWidth: true
        Layout.preferredHeight: 62
        radius: Theme.radiusControl
        color: Theme.bg
        border.color: calc.selected ? Theme.accent : Theme.border
        border.width: Theme.borderWidth - 1
        UqText {
            anchors.left: parent.left
            anchors.right: copyAnswer.left
            anchors.top: parent.top
            anchors.margins: Theme.gapIn + 2
            baseFamily: Theme.fontMono
            elide: Text.ElideLeft
            horizontalAlignment: Text.AlignRight
            text: CP.pretty(calc.item ? calc.item.subtitle : "") || " "
            color: Theme.textMuted
        }
        UqText {
            objectName: "lookseedoCalcAnswer"
            anchors.left: parent.left
            anchors.right: copyAnswer.left
            anchors.bottom: parent.bottom
            anchors.margins: Theme.gapIn + 2
            baseFamily: Theme.fontMono
            elide: Text.ElideLeft
            horizontalAlignment: Text.AlignRight
            text: "= " + String(calc.item ? calc.item.title : "")
            color: calc.pending ? Theme.textMuted : Theme.text
            font.pixelSize: Math.round(Theme.fontSize * 2.2)
        }
        UqCopy {
            id: copyAnswer
            anchors.right: parent.right
            anchors.rightMargin: Theme.gapIn
            anchors.verticalCenter: parent.verticalCenter
            focusPolicy: Qt.NoFocus
            copyText: calc.item && !calc.pending ? String(calc.item.title) : ""
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Theme.gapOut
        // Functions, brackets and constants.
        GridLayout {
            readonly property real share: Math.round((calc.width - Theme.gapOut) * 0.4)
            Layout.preferredWidth: share
            Layout.maximumWidth: share
            columns: 3
            rowSpacing: Theme.gapIn
            columnSpacing: Theme.gapIn
            Repeater {
                model: [].concat.apply([], CP.SCI)
                delegate: CalcKey { required property var modelData; key: modelData; strong: false }
            }
        }
        // Numbers and the four sums.
        GridLayout {
            Layout.fillWidth: true
            columns: 4
            rowSpacing: Theme.gapIn
            columnSpacing: Theme.gapIn
            Repeater {
                model: [].concat.apply([], CP.PAD)
                delegate: CalcKey {
                    required property var modelData
                    key: modelData
                    strong: /^[0-9.]$/.test(modelData.id)
                }
            }
        }
    }

    component CalcKey: UqPick {
        id: k
        property var key
        // A number key: drawn a step brighter than the operators.
        property bool strong
        objectName: "calcKey-" + key.id
        Layout.fillWidth: true
        Layout.preferredWidth: 1
        Layout.preferredHeight: calc.keyHeight
        selected: calc.keys && calc.keys.lit === key.id
        hovered: keyMouse.containsMouse
        fade: false
        rest: key.id === "equals" ? Theme.seeThrough(Theme.accent, 0.35)
            : (strong ? Theme.overlay : Theme.surfaceAlt)
        Accessible.role: Accessible.Button
        Accessible.name: key.label
        UqText {
            anchors.centerIn: parent
            text: k.key.label
            color: k.ink
            font.pixelSize: Theme.fontSize + (k.strong || k.key.id === "equals" ? 3 : 1)
        }
        MouseArea {
            id: keyMouse
            anchors.fill: parent
            hoverEnabled: true
            onClicked: calc.keys.press(k.key.id)
        }
    }
}
