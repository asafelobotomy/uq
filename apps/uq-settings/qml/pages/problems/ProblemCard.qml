// Problems: one warning or error, with what it means, what to do and how often it happened, a
// button that fixes it (asking first when something could be lost), a command to copy, a button
// to the Settings page that helps, Copy report, and Hide (or Show again, for one that is hidden). The
// message comes from the log, so it is shown through UqLabel (plain text).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "problems.js" as Words
import "../../components/plain.js" as Plain

SettingsCard {
    id: card

    // Passed in from ProblemsPage.qml.
    property var problem: ({})
    property bool aside: false
    property bool busy: false
    /// The Settings page that helps; "" when there is none, or its app isn't installed.
    property string pageName: ""
    signal hide(string key, bool on)
    signal fix(string code)
    signal report(string code)

    readonly property string severity: String(card.problem.severity || "")
    readonly property string who: Words.sourceName(card.problem.source)
        + (card.problem.owner && card.problem.owner !== "uQ"
           && card.problem.owner !== card.problem.source ? " (" + card.problem.owner + ")" : "")

    objectName: "problem"
    title: Words.titleOf(card.problem)
    iconName: card.severity === "error" ? "dialog-error" : (card.severity === "warn" ? "dialog-warning" : "dialog-information")
    opacity: card.aside ? 0.7 : 1

    RowLayout {
        spacing: Kirigami.Units.smallSpacing
        Layout.fillWidth: true

        UqLabel {
            objectName: "problemWhen"
            text: card.problem.code + " · " + card.who + " · " + Words.timesText(card.problem, new Date())
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        UqCopy {
            objectName: "copyProblem"
            copyText: [card.title, "Code: " + card.problem.code + " (" + card.who + ")",
                Words.plain(card.problem.means), card.problem.message].filter(s => s && s !== "").join("\n")
            Layout.alignment: Qt.AlignTop
        }
    }
    UqLabel {
        text: Words.plain(card.problem.means)
        visible: text !== ""
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    UqLabel {
        text: card.problem.fix ? "What to do: " + Words.plain(card.problem.fix) : ""
        visible: text !== ""
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    // A command to run by hand: what needs an administrator, or a look first.
    RowLayout {
        visible: !!card.problem.command
        spacing: Kirigami.Units.smallSpacing
        Layout.fillWidth: true

        UqLabel {
            objectName: "problemCommand"
            text: String(card.problem.command || "")
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.WrapAnywhere
            Layout.fillWidth: true
            Accessible.name: "Command: " + text
        }
        UqCopy {
            objectName: "copyCommand"
            copyText: String(card.problem.command || "")
            Layout.alignment: Qt.AlignTop
        }
    }
    UqLabel {
        objectName: "problemMessage"
        text: String(card.problem.message || "")
        font.family: Kirigami.Theme.fixedWidthFont.family
        font.pointSize: Math.max(7, Kirigami.Theme.defaultFont.pointSize - 1)
        opacity: 0.6
        wrapMode: Text.WrapAnywhere
        maximumLineCount: 4
        elide: Text.ElideRight
        Layout.fillWidth: true
    }
    RowLayout {
        spacing: Kirigami.Units.smallSpacing
        Layout.fillWidth: true

        ChoiceButton {
            objectName: "fixProblem"
            label: String(card.problem.button || "")
            iconName: "tools-wizard"
            highlighted: true
            visible: label !== ""
            enabled: !card.busy
            onClicked: {
                if (card.problem.ask)
                    ask.open();
                else
                    card.fix(card.problem.code);
            }
        }
        ChoiceButton {
            objectName: "openPage"
            label: "Open " + card.pageName
            iconName: "go-next"
            visible: card.pageName !== ""
            onClicked: App.showPage(card.problem.page, "")
        }
        Item {
            Layout.fillWidth: true
        }
        ChoiceButton {
            objectName: "reportProblem"
            label: "Copy report"
            iconName: "edit-copy"
            flat: true
            enabled: !card.busy
            tip: "Copy a report to send to the developer. Window titles and names are taken out"
            onClicked: card.report(card.problem.code)
        }
        ChoiceButton {
            objectName: "hideProblem"
            label: card.aside ? "Show again" : "Hide"
            iconName: card.aside ? "view-visible" : "view-hidden"
            flat: true
            enabled: !card.busy
            Accessible.name: label + ": " + card.title
            QQC2.ToolTip.visible: hovered && !card.aside
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            QQC2.ToolTip.text: "Leave this off the page, also when it happens again"
            onClicked: card.hide(card.problem.key, !card.aside)
        }
    }

    Kirigami.PromptDialog {
        id: ask

        objectName: "fixConfirm"
        title: Plain.plain(String(card.problem.button || "") + "?")
        ColumnLayout {
            UqLabel {
                text: String(card.problem.ask || "")
                wrapMode: Text.Wrap
                Layout.fillWidth: true
                Layout.preferredWidth: Kirigami.Units.gridUnit * 24
            }
        }
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: [
            Kirigami.Action {
                text: Plain.plain(String(card.problem.button || ""))
                icon.name: "tools-wizard"
                onTriggered: {
                    ask.close();
                    card.fix(card.problem.code);
                }
            }
        ]
    }
}
