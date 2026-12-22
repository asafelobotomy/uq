// Problems: what went wrong lately, in plain words. Crashes first (CrashesCard), then background
// services that stopped (StoppedServicesCard), each drive's health (DriveHealthCard), apps
// installed more than once (DuplicateAppsCard), then one card per warning or error (ProblemCard)
// that uQ, its apps or the computer itself logged in the chosen time. A problem the person knows
// about can be hidden. Messages, file names and app names come from logs and other programs, so
// every one is shown through UqLabel (plain text). docs/diagnostics.md.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../components"
import "problems"
import "problems/problems.js" as Words

SettingsPage {
    id: page

    readonly property var snap: {
        try {
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool loaded: snap.hours !== undefined
    readonly property var problems: snap.problems || []
    readonly property var hidden: snap.hidden || []
    readonly property var hiddenServices: snap.hiddenServices || []
    /// The hidden problems are listed too.
    property bool showHidden: false
    readonly property int hours: snap.hours || 24
    property int noticeSeen: 0
    /// The name of each page there is, apps' own among them.
    readonly property var pageNames: {
        try {
            return Object.fromEntries(JSON.parse(App.pagesJson).map(p => [p.id, p.name]));
        } catch (e) {
            return {};
        }
    }

    function refresh() {
        pm.refresh();
    }
    function showNews() {
        const notice = page.snap.notice;
        if (notice && notice.seq > page.noticeSeen) {
            page.noticeSeen = notice.seq;
            noticeMessage.dismissed = false;
            noticeMessage.lines = notice.text !== "" ? [notice.text] : [];
        }
    }

    ProblemsModel {
        id: pm
        onStateJsonChanged: page.showNews()
    }

    banners: [
        RuleMessage {
            objectName: "problemsError"
            negative: true
            closable: true
            lines: pm.error !== "" ? ["That wasn't done: " + pm.error] : []
            Layout.fillWidth: true
        },
        RuleMessage {
            id: noticeMessage
            objectName: "problemsNotice"
            Layout.fillWidth: true
        }
    ]

    SettingsTab {
        title: "Problems"
        iconName: "dialog-warning"

        CrashesCard {
            loaded: page.loaded
            busy: pm.busy
            crashes: page.snap.crashes || []
            onCopyReport: id => pm.copyReport(id)
            onOpenReport: id => pm.openReport(id)
            onDismiss: id => pm.dismiss(id)
        }

        StoppedServicesCard {
            loaded: page.loaded
            busy: pm.busy
            services: page.snap.services || []
            onStart: (unit, system) => pm.startService(unit, system)
            onHide: key => pm.hide(key, true)
        }

        DriveHealthCard {
            loaded: page.loaded
            busy: pm.busy
            health: page.snap.driveHealth || ({})
            onCheck: pm.checkDrives()
        }

        DuplicateAppsCard {
            loaded: page.loaded
            busy: pm.busy
            dupes: page.snap.duplicates || ({})
            onSetAside: (sig, on) => pm.ignoreDupe(sig, on)
            onRemove: (sig, id) => pm.removeCopy(sig, id)
        }

        SettingsCard {
            objectName: "problemsCard"
            title: "Warnings and errors"
            iconName: "dialog-warning"
            help: "What went wrong in uQ, in its apps and in the computer itself: apps that crashed or were closed because memory ran out, graphics, drive and heat problems, and times it stopped without shutting down. Each has a code, so it can be looked up and reported."
            wide: true

            SettingRow {
                settingId: "problems"
                iconName: "view-calendar-day"
                label: "Show the last"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.ButtonGroup {
                    id: spanGroup
                }
                ChoiceButton {
                    objectName: "span-1"
                    label: "Hour"
                    checkable: true
                    checked: page.hours === 1
                    QQC2.ButtonGroup.group: spanGroup
                    onClicked: pm.setHours(1)
                }
                ChoiceButton {
                    objectName: "span-24"
                    label: "Day"
                    checkable: true
                    checked: page.hours === 24
                    QQC2.ButtonGroup.group: spanGroup
                    onClicked: pm.setHours(24)
                }
                ChoiceButton {
                    objectName: "span-168"
                    label: "Week"
                    checkable: true
                    checked: page.hours === 168
                    QQC2.ButtonGroup.group: spanGroup
                    onClicked: pm.setHours(168)
                }
            }
            UqLabel {
                objectName: "noProblems"
                text: page.loaded ? "Nothing went wrong in this time." : "Looking…"
                visible: page.problems.length === 0
                opacity: 0.7
                Layout.leftMargin: Kirigami.Units.largeSpacing
            }
            RowLayout {
                visible: page.hidden.length + page.hiddenServices.length > 0
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing

                UqLabel {
                    objectName: "hiddenCount"
                    text: Words.hiddenText(page.hidden.length + page.hiddenServices.length)
                    opacity: 0.7
                }
                ChoiceButton {
                    objectName: "showHidden"
                    label: page.showHidden ? "Don't list them" : "List them"
                    iconName: page.showHidden ? "view-hidden" : "view-visible"
                    flat: true
                    Accessible.description: "The problems you hid"
                    onClicked: page.showHidden = !page.showHidden
                }
            }
            Repeater {
                model: page.showHidden ? page.hiddenServices : []
                delegate: RowLayout {
                    id: aside

                    required property var modelData

                    objectName: "hiddenService"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing

                    UqLabel {
                        text: aside.modelData.name + " · " + aside.modelData.why
                        opacity: 0.7
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    QQC2.Button {
                        text: "Show again"
                        icon.name: "view-visible"
                        flat: true
                        enabled: !pm.busy
                        Accessible.name: "Show again: " + aside.modelData.name
                        onClicked: pm.hide(aside.modelData.key, false)
                    }
                }
            }
            UqLabel {
                objectName: "otherCount"
                text: page.snap.other > 0
                      ? (page.snap.other === 1 ? "1 other message" : page.snap.other + " other messages")
                        + " from Qt and other libraries aren't listed. The full log is in a terminal: uqctl log"
                      : ""
                visible: text !== ""
                opacity: 0.6
                wrapMode: Text.Wrap
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
            }
        }

        // One card per problem, newest first, then the hidden ones when they are asked for.
        Repeater {
            model: page.problems.concat(page.showHidden ? page.hidden : [])
            delegate: ProblemCard {
                required property var modelData
                required property int index

                problem: modelData
                aside: index >= page.problems.length
                busy: pm.busy
                pageName: String(modelData.pageName || page.pageNames[modelData.page] || "")
                onHide: (key, on) => pm.hide(key, on)
                onFix: code => pm.fix(code)
                onReport: code => pm.reportOn(code)
            }
        }
    }
}
