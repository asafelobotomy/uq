// Add or change one wallpaper rule: a name, when it applies (a time of day, dates, days of the
// week and a state of the desktop; every one switched on must hold) and the picture or
// slideshow folder it shows. `ruleChosen` gives the rule in uqd's shape (pages/wallpaper/rules.js).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../../components"
import "rules.js" as RJ

Kirigami.Dialog {
    id: dialog

    /// The rule's place in the list, -1 for a new one.
    property int index: -1
    /// A function turning a dialog's file:// URL into a local path.
    property var toPath: url => String(url)
    property var days: []
    property string problem
    readonly property alias nameField: nameBox
    readonly property alias timeFromField: timeFrom
    readonly property alias timeToField: timeTo
    readonly property alias pathField: pathBox

    /// The finished rule, for place `index`.
    signal ruleChosen(int index, var rule)

    function start(index, rule) {
        const r = rule || {};
        dialog.index = index;
        dialog.problem = "";
        nameBox.text = r.name || "";
        useTime.checked = !!r.time_from;
        timeFrom.text = r.time_from || "21:00";
        timeTo.text = r.time_to || "06:00";
        useDates.checked = !!r.date_from;
        const from = String(r.date_from || "12-01").split("-");
        const to = String(r.date_to || "12-31").split("-");
        fromMonth.currentIndex = Number(from[0]) - 1;
        fromDay.value = Number(from[1]);
        toMonth.currentIndex = Number(to[0]) - 1;
        toDay.value = Number(to[1]);
        dialog.days = (r.days || []).slice();
        stateBox.currentIndex = Math.max(0, RJ.STATES.findIndex(s => s.id === (r.state || "")));
        folderChoice.checked = !!r.folder;
        pictureChoice.checked = !r.folder;
        pathBox.text = r.folder || r.image || "";
        dialog.open();
    }
    function save() {
        const out = RJ.build({
            name: nameBox.text,
            useTime: useTime.checked,
            timeFrom: timeFrom.text.trim(),
            timeTo: timeTo.text.trim(),
            useDates: useDates.checked,
            dateFrom: RJ.mmdd(fromMonth.currentIndex + 1, fromDay.value),
            dateTo: RJ.mmdd(toMonth.currentIndex + 1, toDay.value),
            days: dialog.days,
            state: RJ.STATES[stateBox.currentIndex] ? RJ.STATES[stateBox.currentIndex].id : "",
            isFolder: folderChoice.checked,
            path: pathBox.text
        });
        if (out.error) {
            dialog.problem = out.error;
            return;
        }
        dialog.ruleChosen(dialog.index, out.rule);
        dialog.close();
    }
    function toggleDay(n) {
        const i = dialog.days.indexOf(n);
        dialog.days = i >= 0 ? dialog.days.filter(d => d !== n) : dialog.days.concat([n]);
    }

    title: index < 0 ? "Add a rule" : "Change the rule"
    standardButtons: Kirigami.Dialog.Cancel
    preferredWidth: Kirigami.Units.gridUnit * 30
    onOpened: nameBox.forceActiveFocus()
    customFooterActions: [
        Kirigami.Action {
            text: "Save"
            icon.name: "document-save"
            onTriggered: dialog.save()
        }
    ]

    FileDialog {
        id: pictureDialog
        title: "Choose a picture"
        nameFilters: ["Images (*.jpg *.jpeg *.png *.webp *.jxl *.avif)"]
        onAccepted: pathBox.text = dialog.toPath(selectedFile)
    }
    FolderDialog {
        id: folderDialog
        title: "Choose a slideshow folder"
        onAccepted: pathBox.text = dialog.toPath(selectedFolder)
    }

    component MonthBox: UqComboBox {
        model: RJ.MONTHS
        Layout.preferredWidth: Kirigami.Units.gridUnit * 5
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        UqLabel {
            text: "Name"
        }
        QQC2.TextField {
            id: nameBox
            objectName: "ruleName"
            maximumLength: 64
            placeholderText: "Such as Evenings"
            Accessible.name: "Name"
            Layout.fillWidth: true
        }

        UqLabel {
            font.bold: true
            text: "When"
            Layout.topMargin: Kirigami.Units.smallSpacing
        }
        UqLabel {
            text: "Everything switched on here must be true at once."
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            QQC2.CheckBox {
                id: useTime
                objectName: "useTime"
                text: "At a time, from"
            }
            QQC2.TextField {
                id: timeFrom
                objectName: "timeFrom"
                enabled: useTime.checked
                inputMask: "99:99"
                Accessible.name: "Start time"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 4
            }
            UqLabel {
                text: "to"
                opacity: useTime.checked ? 1 : 0.5
            }
            QQC2.TextField {
                id: timeTo
                objectName: "timeTo"
                enabled: useTime.checked
                inputMask: "99:99"
                Accessible.name: "End time"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 4
            }
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            QQC2.CheckBox {
                id: useDates
                objectName: "useDates"
                text: "On dates, from"
            }
            QQC2.SpinBox {
                id: fromDay
                enabled: useDates.checked
                from: 1
                to: 31
                Accessible.name: "Start day"
            }
            MonthBox {
                id: fromMonth
                enabled: useDates.checked
                Accessible.name: "Start month"
            }
            UqLabel {
                text: "to"
                opacity: useDates.checked ? 1 : 0.5
            }
            QQC2.SpinBox {
                id: toDay
                enabled: useDates.checked
                from: 1
                to: 31
                Accessible.name: "End day"
            }
            MonthBox {
                id: toMonth
                enabled: useDates.checked
                Accessible.name: "End month"
            }
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            UqLabel {
                text: "On"
            }
            Repeater {
                model: RJ.DAYS
                QQC2.Button {
                    // Same padding as ChoiceButton, so the text never touches the frame.
                    leftPadding: Kirigami.Units.largeSpacing * 1.5
                    rightPadding: Kirigami.Units.largeSpacing * 1.5
                    required property string modelData
                    required property int index
                    objectName: "day-" + (index + 1)
                    checkable: true
                    checked: dialog.days.indexOf(index + 1) >= 0
                    Accessible.name: modelData
                    contentItem: UqLabel {
                        text: modelData
                        horizontalAlignment: Text.AlignHCenter
                    }
                    onClicked: dialog.toggleDay(index + 1)
                }
            }
        }
        UqLabel {
            text: dialog.days.length === 0 ? "No days chosen: every day." : RJ.daysText(dialog.days) + "."
            opacity: 0.7
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            UqLabel {
                text: "While"
            }
            UqComboBox {
                id: stateBox
                objectName: "ruleState"
                model: RJ.STATES.map(s => s.name)
                Accessible.name: "While"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 14
            }
        }

        UqLabel {
            font.bold: true
            text: "Show"
            Layout.topMargin: Kirigami.Units.smallSpacing
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            QQC2.RadioButton {
                id: pictureChoice
                checked: true
                text: "A picture"
            }
            QQC2.RadioButton {
                id: folderChoice
                objectName: "folderChoice"
                text: "A slideshow folder"
            }
        }
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            QQC2.TextField {
                id: pathBox
                objectName: "rulePath"
                placeholderText: folderChoice.checked ? "No folder" : "No picture"
                Accessible.name: folderChoice.checked ? "Folder" : "Picture"
                Layout.fillWidth: true
            }
            QQC2.Button {
                text: "Choose…"
                icon.name: "document-open"
                Accessible.name: "Choose"
                onClicked: (folderChoice.checked ? folderDialog : pictureDialog).open()
            }
        }
        ErrorLine {
            objectName: "ruleProblem"
            visible: dialog.problem !== ""
            text: dialog.problem
            Layout.fillWidth: true
        }
    }
}
