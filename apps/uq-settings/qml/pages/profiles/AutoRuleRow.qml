// One automatic rule: when it applies, what it does, whether it is in force now, and its switch
// and buttons. Profile and screen names come from files and devices: UqLabel only.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../../components"

RowLayout {
    id: row

    property var rule: ({})
    property bool first: false
    property bool idle: true
    readonly property string status: rule.on ? "On now" : rule.waiting ? "You changed it: waits until this ends" : ""

    signal edit
    signal moveUp
    signal remove
    signal switched(bool on)

    spacing: Kirigami.Units.smallSpacing

    component RowButton: QQC2.ToolButton {
        id: button
        display: QQC2.AbstractButton.IconOnly
        enabled: row.idle
        QQC2.ToolTip.text: button.text
        QQC2.ToolTip.visible: button.hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
    }

    ColumnLayout {
        spacing: 0
        opacity: row.rule.off ? 0.6 : 1
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing

        UqLabel {
            objectName: "ruleWhen"
            text: String(row.rule.when || "")
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        UqLabel {
            objectName: "ruleDoes"
            text: String(row.rule.does || "")
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
        }
        UqLabel {
            objectName: "ruleState"
            text: row.status
            visible: text !== ""
            wrapMode: Text.Wrap
            font.bold: true
            color: row.rule.on ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
            Layout.fillWidth: true
        }
    }
    RowButton {
        objectName: "ruleUp"
        text: "Move up"
        icon.name: "go-up"
        visible: !row.first
        onClicked: row.moveUp()
    }
    RowButton {
        objectName: "ruleEdit"
        text: "Change…"
        icon.name: "document-edit"
        onClicked: row.edit()
    }
    RowButton {
        objectName: "ruleRemove"
        text: "Delete"
        icon.name: "edit-delete"
        onClicked: row.remove()
    }
    QQC2.Switch {
        id: onSwitch
        objectName: "ruleSwitch"
        checked: !row.rule.off
        enabled: row.idle
        Accessible.name: "Use this rule: " + row.rule.when
        onToggled: {
            row.switched(onSwitch.checked);
            onSwitch.checked = Qt.binding(() => !row.rule.off);
        }
    }
}
