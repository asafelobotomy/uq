// Profiles' dialog for an automatic rule: when it applies, and what it does. Every condition that
// is set must hold at once.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

Kirigami.Dialog {
    id: dialog

    // Passed in from ProfilesPage.qml.
    property var page
    property var pm

    /// The rule being changed; no id for a new one.
    property string ruleId: ""
    property bool ruleOff: false
    property var days: []
    readonly property var auto: page.snap.auto || {}
    readonly property var modes: auto.modes || []
    readonly property var screens: auto.screens || []
    /// A desktop computer isn't asked about its battery, unless the rule already does.
    readonly property bool battery: auto.battery === true || power.currentIndex > 0 || below.checked
    readonly property var dayNames: ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    /// The choices behind the boxes, in their order; "" leaves that alone.
    property var profileIds: [""]
    property var modeIds: ["", "dnd"]

    readonly property bool timesOk: !timed.checked || (from.acceptableInput && to.acceptableInput && from.text !== to.text)
    readonly property bool hasWhen: game.checked || power.currentIndex > 0 || below.checked || screen.currentIndex > 0 || days.length > 0 || timed.checked
    readonly property bool hasWhat: profile.currentIndex > 0 || hold.currentIndex > 0
    readonly property bool canSave: page.idle && timesOk && hasWhen && hasWhat
    /// Why Save is off, in words.
    readonly property string missing: !hasWhen ? "Choose when it applies." : !timesOk ? "Give a start and an end time, such as 09:00 and 17:00." : !hasWhat ? "Choose a profile, or what notifications should do." : ""

    function start(rule) {
        const profiles = [""].concat(page.profiles.map(p => p.id));
        const names = ["Leave it as it is"].concat(page.profiles.map(p => String(p.name)));
        const holds = ["", "dnd"].concat(dialog.modes.map(m => m.id));
        const holdNames = ["Leave them as they are", "Do not disturb"].concat(dialog.modes.map(m => m.name + " focus"));
        // A profile or mode that is gone stays chosen, so saving doesn't silently change it.
        if (rule.profile && profiles.indexOf(rule.profile) < 0) {
            profiles.push(rule.profile);
            names.push(rule.profile);
        }
        if (rule.notifications && holds.indexOf(rule.notifications) < 0) {
            holds.push(rule.notifications);
            holdNames.push(rule.notifications + " focus");
        }
        dialog.profileIds = profiles;
        dialog.modeIds = holds;
        profile.model = names;
        hold.model = holdNames;
        profile.currentIndex = Math.max(0, profiles.indexOf(rule.profile || ""));
        hold.currentIndex = Math.max(0, holds.indexOf(rule.notifications || ""));

        dialog.ruleId = rule.id || "";
        dialog.ruleOff = rule.off === true;
        dialog.days = rule.days || [];
        game.checked = rule.game === true;
        power.currentIndex = ["", "battery", "plugged"].indexOf(rule.power || "");
        below.checked = rule.battery_below !== undefined;
        level.value = rule.battery_below || 20;
        screen.model = ["Doesn't matter", "Any screen but the laptop's own"].concat(dialog.screens);
        screen.currentIndex = !rule.screen ? 0 : rule.screen === "any" ? 1 : 2 + dialog.screens.indexOf(rule.screen);
        timed.checked = rule.time_from !== undefined;
        from.text = rule.time_from || "09:00";
        to.text = rule.time_to || "17:00";
        dialog.open();
    }
    function rule() {
        const r = { id: dialog.ruleId };
        if (dialog.ruleOff)
            r.off = true;
        if (profile.currentIndex > 0)
            r.profile = dialog.profileIds[profile.currentIndex];
        if (hold.currentIndex > 0)
            r.notifications = dialog.modeIds[hold.currentIndex];
        if (game.checked)
            r.game = true;
        if (power.currentIndex > 0)
            r.power = ["", "battery", "plugged"][power.currentIndex];
        if (below.checked)
            r.battery_below = level.value;
        if (screen.currentIndex > 0)
            r.screen = screen.currentIndex === 1 ? "any" : dialog.screens[screen.currentIndex - 2];
        if (dialog.days.length > 0)
            r.days = dialog.days.slice().sort();
        if (timed.checked) {
            r.time_from = from.text;
            r.time_to = to.text;
        }
        return r;
    }
    function save() {
        if (!dialog.canSave)
            return;
        pm.saveRule(JSON.stringify(dialog.rule()));
        dialog.close();
    }

    title: dialog.ruleId === "" ? "New rule" : "Change the rule"
    standardButtons: Kirigami.Dialog.Cancel
    preferredWidth: Kirigami.Units.gridUnit * 32
    customFooterActions: [
        Kirigami.Action {
            text: dialog.ruleId === "" ? "Add" : "Save"
            icon.name: "document-save"
            enabled: dialog.canSave
            onTriggered: dialog.save()
        }
    ]

    component TimeField: QQC2.TextField {
        inputMethodHints: Qt.ImhPreferNumbers
        validator: RegularExpressionValidator {
            regularExpression: /^([01]\d|2[0-3]):[0-5]\d$/
        }
        Layout.preferredWidth: Kirigami.Units.gridUnit * 4
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Kirigami.Heading {
            level: 4
            text: "While all of this is true"
        }
        QQC2.CheckBox {
            id: game
            objectName: "ruleGame"
            text: "A game is open"
        }
        SettingRow {
            label: "Power"
            visible: dialog.battery
            Layout.fillWidth: true
            UqComboBox {
                id: power
                objectName: "rulePower"
                model: ["Doesn't matter", "On the battery", "Plugged in"]
                Accessible.name: "Power"
            }
        }
        RowLayout {
            visible: dialog.battery
            QQC2.CheckBox {
                id: below
                objectName: "ruleBelow"
                text: "The battery is below"
            }
            QQC2.SpinBox {
                id: level
                from: 1
                to: 100
                enabled: below.checked
                Accessible.name: "Battery level in percent"
            }
            UqLabel {
                text: "%"
            }
        }
        SettingRow {
            label: "Connected screen"
            Layout.fillWidth: true
            UqComboBox {
                id: screen
                objectName: "ruleScreen"
                model: ["Doesn't matter"]
                Accessible.name: "Connected screen"
            }
        }
        UqLabel {
            text: dialog.days.length === 0 ? "Days: every day" : "Days"
            Layout.topMargin: Kirigami.Units.smallSpacing
        }
        Flow {
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Repeater {
                model: dialog.dayNames
                ChoiceButton {
                    required property string modelData
                    required property int index
                    objectName: "ruleDay" + (index + 1)
                    checkable: true
                    checked: dialog.days.indexOf(index + 1) >= 0
                    implicitWidth: Kirigami.Units.gridUnit * 3.6
                    label: modelData.substring(0, 3)
                    tip: modelData
                    onClicked: {
                        const day = index + 1;
                        const others = dialog.days.filter(d => d !== day);
                        dialog.days = checked ? others.concat([day]) : others;
                        checked = Qt.binding(() => dialog.days.indexOf(index + 1) >= 0);
                    }
                }
            }
        }
        RowLayout {
            QQC2.CheckBox {
                id: timed
                objectName: "ruleTimed"
                text: "The time is from"
            }
            TimeField {
                id: from
                objectName: "ruleFrom"
                enabled: timed.checked
                Accessible.name: "From (HH:MM)"
            }
            UqLabel {
                text: "to"
            }
            TimeField {
                id: to
                objectName: "ruleTo"
                enabled: timed.checked
                Accessible.name: "To (HH:MM)"
            }
        }
        Kirigami.Heading {
            level: 4
            text: "Use this"
            Layout.topMargin: Kirigami.Units.largeSpacing
        }
        SettingRow {
            iconName: "bookmarks"
            label: "Profile"
            Layout.fillWidth: true
            UqComboBox {
                id: profile
                objectName: "ruleProfile"
                model: ["Leave it as it is"]
                Accessible.name: "Profile"
            }
        }
        SettingRow {
            iconName: "notifications"
            label: "Notifications"
            // Without noti-fi there is nothing to hold them back.
            visible: dialog.auto.modes !== null || hold.currentIndex > 0
            Layout.fillWidth: true
            UqComboBox {
                id: hold
                objectName: "ruleHold"
                model: ["Leave them as they are", "Do not disturb"]
                Accessible.name: "Notifications"
            }
        }
        UqLabel {
            objectName: "ruleMissing"
            text: dialog.missing
            visible: text !== ""
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
        }
    }
}
