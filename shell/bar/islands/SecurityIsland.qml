import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import QtQuick.Effects
import "../../core"
import "../../services"
import ".."
import "../../logic/security.js" as Sec

// Security status (`security`), from oysterAV when it is installed (`oyst-cli status summary
// --deep --json`: ok, warning or threat, with the reasons). Icon: oysterAV's own icon (a coloured
// ring when it isn't installed), green, yellow or red by the state; oysterAV's tray icon stays out
// of the Tray island while this island is on the bar. Small, Medium and Large add the word. A
// click lists why, updates every set of definitions and opens oysterAV's Security page in Settings. Until oysterAV's first-time
// setup has run (the summary says `setup_completed: false`) the island is red and reads "Set up",
// and a click opens the Setup tab of that page instead of the popup. The reading and its
// notifications (setup needed; the state got worse) are services/SecurityStatus.qml, shared by
// every screen's bar, so a second screen sends no second notification. While a scan runs oysterAV's icon takes the accent colour and
// pulses (steady under Reduce motion), the word reads "Scanning 42%" and the popup shows a progress
// bar. Hidden while oysterAV isn't installed or can't answer, with one exception: when oysterAV's
// program is gone while its protection was on, the island stays, red, and reads "oysterAV missing". With oysterAV there and tamper protection off it is red and reads "Protection is off",
// and the popup's first row turns it on. Everything the summary says is plain text and cut to length.
Island {
    id: root

    // oysterAV's state, read once for every screen (services/SecurityStatus.qml).
    readonly property var summary: SecurityStatus.summary
    readonly property bool failed: SecurityStatus.failed
    readonly property bool setupNeeded: SecurityStatus.setupNeeded
    readonly property string state: SecurityStatus.state
    readonly property var reasons: SecurityStatus.reasons
    readonly property var scan: SecurityStatus.scan
    readonly property bool scanning: SecurityStatus.scanning
    readonly property string alarm: SecurityStatus.alarm
    readonly property string word: setupNeeded ? "Set up"
        : alarm !== "" ? Sec.alarmWord(alarm)
        : scanning ? Sec.scanWord(scan)
        : state === "ok" ? "Protected"
        : (state === "threat" ? "Threat found" : (state === "warning" ? "Needs attention" : "Security"))
    readonly property color tint: setupNeeded || alarm !== "" ? Theme.error
        : scanning ? Theme.accent
        : state === "ok" ? Theme.success
        : (state === "threat" ? Theme.error : (state === "warning" ? Theme.warning : Theme.textMuted))

    shown: (summary !== null && !failed) || alarm === "missing"
    Accessible.role: Accessible.Button
    Accessible.name: setupNeeded ? "Security: first-time setup needed. Open setup"
        : "Security: " + word + ". Show details"

    RowLayout {
        anchors.centerIn: parent
        width: Math.min(implicitWidth, root.room)
        spacing: Theme.gapIn
        // oysterAV's own icon, shown in its colours' place: green, yellow or red by the status
        // (the same tint as the ring). Without the icon installed, a ring of that colour.
        Item {
            Layout.preferredWidth: 20
            Layout.preferredHeight: 20
            // While a scan runs the icon takes the accent colour and pulses (steady under Reduce motion).
            SequentialAnimation on opacity {
                running: root.scanning && !Settings.reduceMotion && root.visible
                loops: Animation.Infinite
                NumberAnimation { from: 1; to: 0.35; duration: Motion.base * 8; easing.type: Easing.InOutSine }
                NumberAnimation { from: 0.35; to: 1; duration: Motion.base * 8; easing.type: Easing.InOutSine }
            }
            IconImage {
                id: appIcon
                anchors.fill: parent
                visible: false
                implicitSize: 20
                // The icon theme's oysterav, else the file oysterAV installs into hicolor itself, so the
                // island shows it on a desktop whose icon theme lookup misses it.
                source: Quickshell.iconPath("oysterav", true) || "file:///usr/share/icons/hicolor/128x128/apps/oysterav.png"
            }
            MultiEffect {
                anchors.fill: parent
                visible: appIcon.status === Image.Ready
                source: appIcon
                colorization: 0.9
                colorizationColor: root.tint
            }
            Rectangle {
                anchors.centerIn: parent
                visible: appIcon.status !== Image.Ready
                width: 16
                height: 16
                radius: 8
                color: "transparent"
                border.width: 2
                border.color: root.tint
                Rectangle {
                    anchors.centerIn: parent
                    width: 8
                    height: 8
                    radius: 4
                    color: root.tint
                }
            }
        }
        UqText {
            visible: !root.isIcon
            text: root.word
            Layout.fillWidth: true
        }
    }

    MouseArea {
        anchors.fill: parent
        onClicked: {
            if (root.setupNeeded) {
                popup.hide();
                root.openSetup();
            } else {
                popup.open && popup.anchorItem === root ? popup.hide() : popup.show(root, details);
            }
        }
    }

    LazyPopup {
        id: popup
    }

    // The Setup tab of oysterAV's Security page: the first-time setup, run from Settings.
    function openSetup() {
        Quickshell.execDetached(["uq-settings", "--page", "oysterav-security", "--setting", "setup"]);
    }

    function tintOf(st) {
        return st === "ok" ? Theme.success : (st === "threat" ? Theme.error
            : (st === "warning" ? Theme.warning : Theme.textMuted));
    }

    // The popup, left-aligned like the other islands' popups: the state, what needs a look, the
    // rows (labels in one column, values lined up beside them), then the actions.
    Component {
        id: details
        ColumnLayout {
            id: box
            spacing: Theme.gapIn
            width: Theme.fontSize * 26
            readonly property var facts: root.alarm === "missing" ? [] : Sec.facts(root.summary)
            readonly property var checks: root.alarm === "missing" ? [] : Sec.checks(root.summary)
            readonly property var extra: root.alarm === "missing" ? [] : Sec.extraReasons(root.summary)
            readonly property bool busy: SecurityStatus.definitions === "running"

            TextMetrics {
                id: labelSize
                font.family: Theme.fontUi
                font.pixelSize: Theme.fontSize
                text: Sec.longestLabel(box.facts.concat(box.checks))
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: Theme.gapIn
                spacing: Theme.gapIn
                Rectangle {
                    Layout.preferredWidth: 10
                    Layout.preferredHeight: 10
                    radius: 5
                    color: root.tint
                }
                UqText {
                    text: root.word
                    baseBold: true
                    Layout.fillWidth: true
                }
            }
            UqText {
                visible: root.alarm !== ""
                text: root.alarm === "missing"
                    ? "oysterAV was protecting this computer and its program is gone. If you didn't remove it, treat this as a warning sign and put it back."
                    : "The scanners and their settings aren't guarded. Turning protection on asks for an administrator's password."
                Layout.fillWidth: true
                Layout.leftMargin: Theme.gapIn
                wrapMode: Text.Wrap
            }
            MenuRow {
                Layout.fillWidth: true
                visible: root.alarm !== ""
                text: root.alarm === "missing" ? "How to put it back\u2026" : "Turn protection on"
                onActivated: {
                    popup.hide();
                    if (root.alarm === "missing") {
                        Quickshell.execDetached(["uq-settings", "--page", "problems"]);
                    } else {
                        Quickshell.execDetached(["oyst-cli", "protection", "on"]);
                        SecurityStatus.refreshSoon();
                    }
                }
                Component.onCompleted: {
                    if (visible)
                        forceActiveFocus();
                }
            }
            Repeater {
                model: box.extra
                delegate: UqText {
                    required property string modelData
                    text: modelData
                    color: root.tint
                    Layout.fillWidth: true
                    Layout.leftMargin: Theme.gapIn
                    wrapMode: Text.Wrap
                }
            }

            // The running scan: a flat bar with how far it has got and which scanner is at work.
            ColumnLayout {
                Layout.fillWidth: true
                Layout.leftMargin: Theme.gapIn
                Layout.rightMargin: Theme.gapIn
                visible: root.scanning && root.alarm !== "missing"
                spacing: Theme.gapIn
                Rectangle {
                    Layout.fillWidth: true
                    visible: root.scan !== null && root.scan.known
                    height: 6
                    radius: 3
                    color: Theme.surfaceAlt
                    Rectangle {
                        objectName: "scanFill"
                        height: parent.height
                        radius: parent.radius
                        color: Theme.accent
                        width: parent.width * (root.scan && root.scan.known ? root.scan.percent / 100 : 0)
                        Behavior on width { NumberAnimation { duration: Motion.base; easing.type: Motion.easing } }
                    }
                }
                UqText {
                    Layout.fillWidth: true
                    color: Theme.textMuted
                    text: root.scan === null ? "" : (root.scan.known ? root.scan.percent + "%" : "Scan running\u2026")
                        + (root.scan !== null && root.scan.pack !== "" ? " \u00b7 " + root.scan.pack : "")
                }
            }

            Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border; visible: root.alarm !== "missing" }

            // What oysterAV knows, then its system checks: a label column and a value column.
            Repeater {
                model: box.facts.concat(box.checks)
                delegate: RowLayout {
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    Layout.leftMargin: Theme.gapIn
                    Layout.rightMargin: Theme.gapIn
                    // A little room between the facts and the checks.
                    Layout.topMargin: index === box.facts.length && index > 0 ? Theme.gapIn : 0
                    spacing: Theme.gapOut
                    UqText {
                        text: modelData.label
                        color: Theme.textMuted
                        Layout.preferredWidth: Math.ceil(labelSize.advanceWidth)
                        Layout.alignment: Qt.AlignTop
                    }
                    UqText {
                        text: modelData.value
                        color: root.tintOf(modelData.state === "muted" ? "" : modelData.state)
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignTop
                        wrapMode: Text.Wrap
                    }
                }
            }

            Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border; visible: root.alarm !== "missing" }

            // Every set of definitions oysterAV uses, without opening it; no password. The popup
            // stays open and the row says how it went; it carries on if the popup closes.
            MenuRow {
                Layout.fillWidth: true
                visible: root.alarm !== "missing"
                text: "Update definitions & signatures"
                detail: box.busy ? "Updating\u2026" : (SecurityStatus.definitions === "done" ? "Done"
                    : (SecurityStatus.definitions === "" ? "" : "Not updated"))
                onActivated: SecurityStatus.updateDefinitions()
                Component.onCompleted: {
                    if (root.alarm === "")
                        forceActiveFocus();
                }
            }
            UqText {
                visible: root.alarm !== "missing" && !box.busy && SecurityStatus.definitionsMessage !== ""
                text: SecurityStatus.definitionsMessage
                color: SecurityStatus.definitions === "done" ? Theme.textMuted : Theme.warning
                Layout.fillWidth: true
                Layout.leftMargin: Theme.gapIn
                wrapMode: Text.Wrap
            }
            MenuRow {
                Layout.fillWidth: true
                visible: root.alarm !== "missing"
                text: root.summary && root.summary.scanning === true ? "Scan running\u2026" : "Run a quick scan"
                enabled: !(root.summary && root.summary.scanning === true)
                onActivated: {
                    popup.hide();
                    Quickshell.execDetached(["oyst-cli", "scan", "--profile", "quick"]);
                    SecurityStatus.refreshSoon();
                }
            }
            MenuRow {
                Layout.fillWidth: true
                visible: root.alarm !== "missing"
                text: "Open oysterAV\u2026"
                onActivated: {
                    popup.hide();
                    Quickshell.execDetached(["oysterav"]);
                }
            }
            MenuRow {
                Layout.fillWidth: true
                // oysterAV's page goes with oysterAV.
                visible: root.alarm !== "missing"
                text: "Open Security settings\u2026"
                onActivated: {
                    popup.hide();
                    Quickshell.execDetached(["uq-settings", "--page", "oysterav-security"]);
                }
            }
        }
    }
}
