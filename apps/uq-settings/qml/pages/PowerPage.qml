// Power (spec §2.6): the power mode, the battery, and what closing the lid or pressing the power
// button does. The actions are saved by uQ's system settings helper after an administrator
// password, and take effect after a restart; without the helper they are hidden with a note. A
// service that isn't installed shows "Not available" with the package to install.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../components"
import "power"

SettingsPage {
    id: page

    readonly property var snap: {
        try {
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool loaded: snap.actions !== undefined
    readonly property bool idle: page.loaded && !pm.busy
    readonly property var profiles: snap.profiles || ({})
    readonly property var power: snap.power || ({})
    readonly property var battery: power.battery || null
    readonly property var actions: snap.actions || ({})
    readonly property var saved: actions.saved || ({})
    readonly property var choices: actions.choices || []
    readonly property var sleep: snap.sleep || ({})
    readonly property var can: sleep.can || ({})
    // The actions offered: those that need hibernation only while logind says they work.
    readonly property var offered: choices.filter(c => {
        const key = ({
                "hibernate": "hibernate",
                "suspend-then-hibernate": "suspend_then_hibernate",
                "hybrid-sleep": "hybrid_sleep"
            })[c];
        return key === undefined || page.can[key] === "yes" || page.can[key] === "challenge";
    })
    readonly property var choiceLabels: ({
            "suspend": "Sleep",
            "hibernate": "Hibernate",
            "suspend-then-hibernate": "Sleep, then hibernate",
            "hybrid-sleep": "Sleep and save to disk",
            "poweroff": "Shut down",
            "lock": "Lock the screen",
            "ignore": "Do nothing"
        })
    readonly property var choiceIcons: ({
            "suspend": "system-suspend",
            "hibernate": "system-hibernate",
            "suspend-then-hibernate": "system-suspend-hibernate",
            "hybrid-sleep": "system-suspend-hibernate",
            "poweroff": "system-shutdown",
            "lock": "system-lock-screen",
            "ignore": "dialog-cancel"
        })
    readonly property var profileLabels: ({
            "power-saver": "Power saver",
            "balanced": "Balanced",
            "performance": "Performance"
        })
    readonly property var profileIcons: ({
            "power-saver": "battery-profile-powersave",
            "balanced": "battery-profile-balanced",
            "performance": "battery-profile-performance"
        })
    property int noticeSeen: 0

    /// What logind does unless it is told otherwise, for the marks on changed settings.
    readonly property var actionDefaults: ({
            "lid-action": ["lid", "suspend"],
            "lid-action-ac": ["lid_on_ac", "suspend"],
            "power-key-action": ["power_key", "poweroff"]
        })
    readonly property var changedSettings: {
        const out = {};
        for (const [id, [key, normal]] of Object.entries(page.actionDefaults))
            if (page.saved[key] !== undefined && page.saved[key] !== normal)
                out[id] = page.choiceLabels[normal];
        return out;
    }
    function resetSetting(id) {
        const [key, normal] = page.actionDefaults[id];
        page.saveAction(key, page.offered.indexOf(normal));
    }

    /// The combo's entries: the offered actions, and the saved one when it is something else.
    function actionItems(current) {
        const out = page.offered.map(c => ({
                    text: page.choiceLabels[c] || c,
                    icon: page.choiceIcons[c] || ""
                }));
        if (current && page.offered.indexOf(current) < 0)
            out.push({
                text: "Something else (" + current + ")",
                icon: "dialog-question"
            });
        return out;
    }
    function actionIndex(current) {
        const i = page.offered.indexOf(current);
        return i < 0 ? page.offered.length : i;
    }
    function saveAction(key, index) {
        const next = {
            lid: page.saved.lid,
            lid_on_ac: page.saved.lid_on_ac,
            power_key: page.saved.power_key
        };
        next[key] = page.offered[index];
        pm.setActions(String(next.lid), String(next.lid_on_ac), String(next.power_key));
    }
    function refresh() {
        pm.refresh();
    }
    function showNews() {
        const notice = page.snap.notice;
        if (notice && notice.seq > page.noticeSeen) {
            page.noticeSeen = notice.seq;
            noticeMessage.show(notice.text !== "" ? [notice.text] : []);
        }
    }

    PowerModel {
        id: pm
        onStateJsonChanged: page.showNews()
    }
    // The model follows UPower and power-profiles-daemon itself (power.rs), so the battery and
    // the power mode update as they change.

    banners: [
        RuleMessage {
            objectName: "powerError"
            negative: true
            closable: false
            lines: pm.error !== "" ? ["That wasn't done: " + pm.error] : []
            Layout.fillWidth: true
        },
        RuleMessage {
            id: noticeMessage
            Layout.fillWidth: true
        }
    ]

    SettingsTab {
        title: "Power"
        iconName: "battery-profile-balanced"

        SettingsCard {
            id: modeCard
            title: "Power mode"
            iconName: "speedometer"
            help: "Balanced suits most uses. Power saver makes the battery last longer; Performance is faster but uses more power."

            SettingRow {
                settingId: "power-mode"
                label: ""
                highlight: App.highlight
                wideControls: true
                visible: page.profiles.available === true
                Layout.fillWidth: true

                QQC2.ButtonGroup {
                    id: profileGroup
                }
                Repeater {
                    model: page.profiles.list || []
                    delegate: QQC2.Button {
                        id: tile
                        required property string modelData
                        readonly property string label: page.profileLabels[modelData] || modelData
                        objectName: "profile-" + modelData
                        checkable: true
                        checked: page.profiles.active === modelData
                        enabled: page.idle
                        QQC2.ButtonGroup.group: profileGroup
                        Accessible.name: tile.label
                        // The three share the row's width equally.
                        Layout.fillWidth: true
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 7
                        Layout.preferredHeight: Kirigami.Units.gridUnit * 4.5
                        contentItem: ColumnLayout {
                            spacing: Kirigami.Units.smallSpacing
                            Kirigami.Icon {
                                source: page.profileIcons[tile.modelData] || "speedometer"
                                implicitWidth: Kirigami.Units.iconSizes.medium
                                implicitHeight: Kirigami.Units.iconSizes.medium
                                Layout.alignment: Qt.AlignHCenter
                                Accessible.ignored: true
                            }
                            UqLabel {
                                text: tile.label
                                font.bold: tile.checked
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                        onClicked: {
                            if (page.profiles.active !== modelData)
                                pm.setProfile(modelData);
                            tile.checked = Qt.binding(() => page.profiles.active === tile.modelData);
                        }
                    }
                }
            }
            RowLayout {
                visible: page.profiles.available === true && !!page.profiles.degraded
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Kirigami.Icon {
                    source: "dialog-warning"
                    implicitWidth: Kirigami.Units.iconSizes.small
                    implicitHeight: Kirigami.Units.iconSizes.small
                    Accessible.ignored: true
                }
                UqLabel {
                    text: "Performance is limited right now (" + String(page.profiles.degraded || "") + ")."
                    wrapMode: Text.Wrap
                    opacity: 0.8
                    Layout.fillWidth: true
                }
            }
            ErrorCard {
                objectName: "profilesMissing"
                visible: page.loaded && page.profiles.available === false
                title: "Not available"
                detail: String(page.profiles.text || "")
                Layout.fillWidth: true
            }
        }

        BatteryCard {
            loaded: page.loaded
            power: page.power
        }

        SettingsCard {
            title: "When you…"
            iconName: "system-shutdown"
            help: page.actions.helper === true ? "Changing these asks for an administrator password. They take effect the next time the computer starts." : ""
            wide: true

            UqLabel {
                objectName: "helperMissing"
                visible: page.loaded && !page.actions.helper
                text: "These can't be changed here: " + String(page.actions.helper_note || "")
                wrapMode: Text.Wrap
                opacity: 0.7
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
            }
            GridLayout {
                visible: page.actions.helper === true
                columns: page.width > Kirigami.Units.gridUnit * 80 ? 3 : 1
                columnSpacing: Kirigami.Units.largeSpacing
                rowSpacing: Kirigami.Units.smallSpacing
                uniformCellWidths: true
                Layout.fillWidth: true
                id: actionsGrid

                SettingRow {
                    settingId: "lid-action"
                    iconName: "computer-laptop"
                    label: "Close the lid"
                    highlight: App.highlight
                    visible: page.power.lid !== false
                    Layout.fillWidth: true

                    IconComboBox {
                        id: lidCombo
                        model: page.actionItems(page.saved.lid)
                        currentIndex: page.actionIndex(page.saved.lid)
                        enabled: page.idle
                        Accessible.name: "When the lid is closed"
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                        onActivated: index => {
                            if (index < page.offered.length)
                                page.saveAction("lid", index);
                            lidCombo.currentIndex = Qt.binding(() => page.actionIndex(page.saved.lid));
                        }
                    }
                }
                SettingRow {
                    settingId: "lid-action-ac"
                    iconName: "battery-full-charging"
                    label: "Close the lid, plugged in"
                    highlight: App.highlight
                    visible: page.power.lid !== false
                    Layout.fillWidth: true

                    IconComboBox {
                        id: lidAcCombo
                        model: page.actionItems(page.saved.lid_on_ac)
                        currentIndex: page.actionIndex(page.saved.lid_on_ac)
                        enabled: page.idle
                        Accessible.name: "When the lid is closed while plugged in"
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                        onActivated: index => {
                            if (index < page.offered.length)
                                page.saveAction("lid_on_ac", index);
                            lidAcCombo.currentIndex = Qt.binding(() => page.actionIndex(page.saved.lid_on_ac));
                        }
                    }
                }
                SettingRow {
                    settingId: "power-key-action"
                    iconName: "system-shutdown"
                    label: "Press the power button"
                    highlight: App.highlight
                    Layout.fillWidth: true

                    IconComboBox {
                        id: keyCombo
                        model: page.actionItems(page.saved.power_key)
                        currentIndex: page.actionIndex(page.saved.power_key)
                        enabled: page.idle
                        Accessible.name: "When the power button is pressed"
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                        onActivated: index => {
                            if (index < page.offered.length)
                                page.saveAction("power_key", index);
                            keyCombo.currentIndex = Qt.binding(() => page.actionIndex(page.saved.power_key));
                        }
                    }
                }
            }
            RowLayout {
                objectName: "pendingNote"
                visible: page.actions.helper === true && page.actions.pending === true
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Kirigami.Icon {
                    source: "system-reboot"
                    implicitWidth: Kirigami.Units.iconSizes.small
                    implicitHeight: Kirigami.Units.iconSizes.small
                    Accessible.ignored: true
                }
                UqLabel {
                    text: "Takes effect the next time the computer starts."
                    wrapMode: Text.Wrap
                    color: Kirigami.Theme.neutralTextColor
                    Layout.fillWidth: true
                }
            }
        }

        SleepModesCard {
            loaded: page.loaded
            idle: page.idle
            sleep: page.sleep
            onTurnOn: pm.hibernateOn()
        }
    }
}
