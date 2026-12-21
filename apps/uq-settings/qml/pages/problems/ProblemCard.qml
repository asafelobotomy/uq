// Problems: one warning or error, with what it means, what to do and how often it happened, a
// button to the Settings page that helps, and Hide (or Show again, for one that is hidden). The
// message comes from the log, so it is shown through UqLabel (plain text).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "problems.js" as Words

SettingsCard {
    id: card

    // Passed in from ProblemsPage.qml.
    property var problem: ({})
    property bool aside: false
    property bool busy: false
    signal hide(string key, bool on)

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
            objectName: "openPage"
            label: "Open " + card.problem.pageName
            iconName: "go-next"
            visible: !!card.problem.page
            onClicked: App.showPage(card.problem.page, "")
        }
        Item {
            Layout.fillWidth: true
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
}
