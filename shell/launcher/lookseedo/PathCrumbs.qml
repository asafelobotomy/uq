pragma ComponentBehavior: Bound
// Over a typed path's rows: the path as steps (~ › Documents › Taxes). A click on a step goes
// back up to that folder, and its contents show in the rows.
import QtQuick
import "../../core"
import "../../logic/panels.js" as Panels

Flow {
    id: crumbs
    // Passed in: the look=see>do_ window and its search field.
    property var root
    property var field

    readonly property var steps: Panels.crumbs(root.searched)
    objectName: "lookseedoCrumbs"
    visible: steps.length > 0
    spacing: 2
    leftPadding: Theme.gapIn

    Repeater {
        model: crumbs.steps
        delegate: Row {
            id: step
            required property var modelData
            required property int index
            spacing: 2
            UqText {
                visible: step.index > 0
                anchors.verticalCenter: parent.verticalCenter
                text: "›"
                color: Theme.textMuted
            }
            UqPick {
                width: label.implicitWidth + Theme.gapIn * 2
                height: 24
                hovered: stepMouse.containsMouse
                rest: Theme.surfaceAlt
                Accessible.role: Accessible.Button
                Accessible.name: "Go to " + step.modelData.path
                UqText {
                    id: label
                    anchors.centerIn: parent
                    text: step.modelData.label
                    color: parent.ink
                }
                MouseArea {
                    id: stepMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: {
                        crumbs.field.text = step.modelData.path;
                        crumbs.root.edited(crumbs.field.text);
                        crumbs.field.forceActiveFocus();
                    }
                }
            }
        }
    }
}
